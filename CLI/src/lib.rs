//! Composition of source checks, verified edits and command diagnostics.
#[path = "Position.rs"]
mod Coordinates;
mod Diagnostics;
#[path = "Arguments.rs"]
mod Options;
#[path = "ProfileSources.rs"]
mod Protected;
#[path = "RuleReporter.rs"]
mod Reporting;
#[path = "SelectedRule.rs"]
mod SelectionMode;
#[path = "SwiftInspector.rs"]
mod Swift;
#[path = "Verifier.rs"]
mod Verification;

use Check::CheckJob;
use Domain::{ReplacementGrouping, SourceReading, SourceWriting};
use EditSafety::EditPlanner;
use Fix::FixJob;
use Lexer::Lexer;
use Options::Arguments;
use Parser::Parser;
use Preferences::{Selection, SeveritySetting};
use Reporting::RuleReporter;
use Rules::Rules;
use SelectionMode::SelectedRule;
use Swift::SwiftInspector;
use Verification::Verifier;
use std::ffi::OsString;
use std::io::Write;

/// Runs the arguments after the executable name and returns the process status.
pub fn run(
    arguments: impl IntoIterator<Item = OsString>,
    reader: &dyn SourceReading,
    writer: &dyn SourceWriting,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> u8 {
    execute(arguments, reader, writer, output, diagnostics).unwrap_or(2)
}

fn execute(
    arguments: impl IntoIterator<Item = OsString>,
    reader: &dyn SourceReading,
    writer: &dyn SourceWriting,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> std::io::Result<u8> {
    let (willFix, paths, rule, isJSON, configuration) = match Arguments::parse(arguments) {
        Ok(Arguments::help) => {
            writeln!(output, "{}", Options::Usage)?;
            output.flush()?;
            return Ok(0);
        }
        Ok(Arguments::version) => {
            writeln!(output, "sift {}", env!("CARGO_PKG_VERSION"))?;
            output.flush()?;
            return Ok(0);
        }
        Ok(Arguments::rules(path)) => return listRules(path, reader, output, diagnostics),
        Ok(Arguments::check(paths, rule, isJSON, configuration)) => {
            (false, paths, rule, isJSON, configuration)
        }
        Ok(Arguments::fix(paths, rule, configuration)) => (true, paths, rule, false, configuration),
        Err(reason) => {
            writeln!(diagnostics, "sift: error: {reason}\n{}", Options::Usage)?;
            diagnostics.flush()?;
            return Ok(2);
        }
    };
    let mut isError = rule.is_some_and(SelectedRule::isError);
    if let Some(file) = configuration.as_deref() {
        let Some(selection) = readSelection(Some(file), reader, diagnostics)? else {
            return Ok(2);
        };
        for (candidate, key, identifier) in SelectedRule::lintRules() {
            match selection.severity(key) {
                SeveritySetting::invalid => {
                    writeln!(
                        diagnostics,
                        "warning: Invalid configuration for '{identifier}' rule. Falling back to default."
                    )?;
                    diagnostics.flush()?;
                }
                SeveritySetting::warning if Some(candidate) == rule => isError = false,
                SeveritySetting::error if Some(candidate) == rule => isError = true,
                _ => (),
            }
        }
    }
    let mut reporter = RuleReporter::new(rule, isJSON, isError, output, diagnostics);
    let sources = Protected::ProfileSources::new(reader, writer, configuration.as_deref());
    let mut status = 0;
    let isReadOnly = matches!(rule, Some(SelectedRule::diagnostic(_)));
    let mut group = if willFix && !isReadOnly && paths.len() > 1 {
        writer.startGroup(paths.len(), configuration.as_deref())
    } else {
        None
    };
    for path in paths {
        if group
            .as_ref()
            .is_some_and(|writes| writes.requiresFlushBefore(&path))
        {
            finishPending(&mut group, &mut reporter, &mut status)?;
        }
        let inspector = SwiftInspector::new(Lexer, Parser, Rules, rule);
        let check = CheckJob::new(&sources, &inspector);
        let result = if !willFix {
            check.run(&path).map(|checked| {
                reporter.report(&path, checked.source(), &checked.analysis().findings)
            })
        } else if isReadOnly {
            // A lint-only fix validates the original revision and never requests a writer.
            check.run(&path).map(|_| Ok(0))
        } else {
            let boundary = match rule {
                Some(SelectedRule::boundary(name)) => Some(name),
                _ => None,
            };
            let verifier = Verifier(EditPlanner::new(&inspector), boundary);
            let job = FixJob::new(&sources, &verifier, &sources);
            match job.prepare(&path) {
                Ok(source) => {
                    if let Some(writes) = group.as_mut()
                        && source.revision().findings.is_empty()
                    {
                        if !source.hasChanges() {
                            continue;
                        }
                        if writes.requiresFlushFor(&source) {
                            finishGroup(writes.as_mut(), &mut reporter, &mut status)?;
                        }
                        match writes.stage(source) {
                            Ok(()) => continue,
                            Err(reason) => Err(reason),
                        }
                    } else {
                        finishPending(&mut group, &mut reporter, &mut status)?;
                        source.writeChanges(&sources).map(|revised| {
                            reporter.report(&path, &revised.source, &revised.findings)
                        })
                    }
                }
                Err(reason) => Err(reason),
            }
        };

        let fileStatus = match result {
            Ok(report) => report?,
            Err(reason) => {
                finishPending(&mut group, &mut reporter, &mut status)?;
                reporter.failure(&path, inspector.failurePosition(), &reason)?;
                2
            }
        };
        status = status.max(fileStatus);
    }
    finishPending(&mut group, &mut reporter, &mut status)?;
    reporter.finish(status)
}

fn finishPending(
    group: &mut Option<Box<dyn ReplacementGrouping + '_>>,
    reporter: &mut RuleReporter<'_>,
    status: &mut u8,
) -> std::io::Result<()> {
    let Some(group) = group else { return Ok(()) };
    finishGroup(group.as_mut(), reporter, status)
}

fn finishGroup(
    group: &mut dyn ReplacementGrouping,
    reporter: &mut RuleReporter<'_>,
    status: &mut u8,
) -> std::io::Result<()> {
    let mut result = Ok(());
    group.finish(&mut |path, reason| {
        *status = 2;
        result = reporter.failure(path, None, reason);
        result.is_ok()
    });
    result
}

fn listRules(
    path: Option<String>,
    reader: &dyn SourceReading,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> std::io::Result<u8> {
    let Some(selection) = readSelection(path.as_deref(), reader, diagnostics)? else {
        return Ok(2);
    };
    for (family, names) in [
        ("lint", selection.lint()),
        ("analyze", selection.analyze()),
        ("format", selection.format()),
    ] {
        for name in names {
            writeln!(output, "{family}/{name}")?;
        }
    }
    for (preferred, fallback) in selection.preferences() {
        writeln!(output, "prefer {preferred} over {fallback}")?;
    }
    output.flush()?;
    Ok(0)
}

fn readSelection(
    path: Option<&str>,
    reader: &dyn SourceReading,
    diagnostics: &mut dyn Write,
) -> std::io::Result<Option<Selection>> {
    let document = path.map(|name| reader.read(name)).transpose();
    match document.and_then(|text| Selection::resolve(text.as_deref())) {
        Ok(selection) => Ok(Some(selection)),
        Err(reason) => {
            let label = path.unwrap_or("sift");
            writeln!(diagnostics, "{label}: error: {reason}")?;
            diagnostics.flush()?;
            Ok(None)
        }
    }
}

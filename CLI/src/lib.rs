//! Composition of source checks, verified edits and command diagnostics.
#[path = "Position.rs"]
mod Coordinates;
mod Diagnostics;
#[path = "Arguments.rs"]
mod Options;
#[path = "RuleReporter.rs"]
mod Reporting;
#[path = "SelectedRule.rs"]
mod SelectionMode;
#[path = "SwiftInspector.rs"]
mod Swift;
#[path = "Verifier.rs"]
mod Verification;

use Check::CheckJob;
use Domain::{SourceReading, SourceWriting};
use EditSafety::EditPlanner;
use Fix::FixJob;
use Lexer::Lexer;
use Options::Arguments;
use Parser::Parser;
use Preferences::Selection;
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
    let (willFix, paths, rule, isJSON) = match Arguments::parse(arguments) {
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
        Ok(Arguments::check(paths, rule, isJSON)) => (false, paths, rule, isJSON),
        Ok(Arguments::fix(paths, rule)) => (true, paths, rule, false),
        Err(reason) => {
            writeln!(diagnostics, "sift: error: {reason}\n{}", Options::Usage)?;
            diagnostics.flush()?;
            return Ok(2);
        }
    };
    let mut reporter = RuleReporter::new(rule, isJSON, output, diagnostics);
    let mut status = 0;
    for path in paths {
        let inspector = SwiftInspector::new(Lexer, Parser, Rules, rule);
        let check = CheckJob::new(reader, &inspector);
        let result = if !willFix {
            check.run(&path).map(|checked| {
                reporter.report(&path, checked.source(), &checked.analysis().findings)
            })
        } else if matches!(rule, Some(SelectedRule::diagnostic(_))) {
            // A lint-only fix validates the original revision and never requests a writer.
            check.run(&path).map(|_| Ok(0))
        } else {
            let boundary = match rule {
                Some(SelectedRule::boundary(name)) => Some(name),
                _ => None,
            };
            let verifier = Verifier(EditPlanner::new(&inspector), boundary);
            FixJob::new(reader, &verifier, writer)
                .run(&path)
                .map(|revised| reporter.report(&path, &revised.source, &revised.findings))
        };

        let fileStatus = match result {
            Ok(report) => report?,
            Err(reason) => {
                reporter.failure(&path, inspector.failurePosition(), &reason)?;
                2
            }
        };
        status = status.max(fileStatus);
    }
    reporter.finish(status)
}

fn listRules(
    path: Option<String>,
    reader: &dyn SourceReading,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> std::io::Result<u8> {
    let document = path.as_deref().map(|name| reader.read(name)).transpose();
    let selection = match document.and_then(|text| Selection::resolve(text.as_deref())) {
        Ok(selection) => selection,
        Err(reason) => {
            let label = path.as_deref().unwrap_or("sift");
            writeln!(diagnostics, "{label}: error: {reason}")?;
            diagnostics.flush()?;
            return Ok(2);
        }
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

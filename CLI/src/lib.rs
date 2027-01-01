//! Composition of source checks, verified edits and command diagnostics.
#[path = "Position.rs"]
mod Coordinates;
mod Diagnostics;
#[path = "Arguments.rs"]
mod Options;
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
use Rules::Rules;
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
    let (willFix, paths) = match Arguments::parse(arguments) {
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
        Ok(Arguments::check(paths)) => (false, paths),
        Ok(Arguments::fix(paths)) => (true, paths),
        Err(reason) => {
            writeln!(diagnostics, "sift: error: {reason}\n{}", Options::Usage)?;
            diagnostics.flush()?;
            return Ok(2);
        }
    };
    let mut status = 0;
    for path in paths {
        let inspector = SwiftInspector::new(Lexer, Parser, Rules);
        let verifier = Verifier(EditPlanner::new(&inspector));
        let check = CheckJob::new(reader, &inspector);
        let fix = FixJob::new(reader, &verifier, writer);
        let result = if willFix {
            fix.run(&path).map(|revised| {
                Diagnostics::report(diagnostics, &path, &revised.source, &revised.findings)
            })
        } else {
            check.run(&path).map(|checked| {
                Diagnostics::report(
                    diagnostics,
                    &path,
                    checked.source(),
                    &checked.analysis().findings,
                )
            })
        };

        let fileStatus = match result {
            Ok(report) => report?,
            Err(reason) => {
                if let Some(position) = inspector.failurePosition() {
                    writeln!(
                        diagnostics,
                        "{path}:{}:{}: error: {reason}",
                        position.line, position.column
                    )?;
                } else {
                    writeln!(diagnostics, "{path}: error: {reason}")?;
                }
                2
            }
        };
        if fileStatus != 0 {
            diagnostics.flush()?;
        }
        status = status.max(fileStatus);
    }
    Ok(status)
}

use crate::Coordinates::Position;
use Entities::Finding;
use std::io::{self, Write};

pub(super) fn report(
    stream: &mut dyn Write,
    path: &str,
    source: &str,
    findings: &[Finding],
) -> io::Result<u8> {
    let mut position = Position::start();
    for finding in findings {
        position.advance(source, finding.span.start());
        let line = position.line;
        let column = position.column;
        writeln!(
            stream,
            "{path}:{line}:{column}: warning: {} [{}]",
            finding.message, finding.ruleID
        )?;
    }
    Ok(u8::from(!findings.is_empty()))
}

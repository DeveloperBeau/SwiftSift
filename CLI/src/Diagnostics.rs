use Entities::Finding;
use std::io::{self, Write};

pub(super) fn report(
    stream: &mut dyn Write,
    path: &str,
    source: &str,
    findings: &[Finding],
) -> io::Result<u8> {
    let mut offset = 0;
    let mut line = 1usize;
    let mut column = 1usize;
    let mut followsCarriageReturn = false;
    for finding in findings {
        let start = finding.span.start();
        // Both jobs return ordered byte ranges in the source they supply.
        for &byte in &source.as_bytes()[offset..start] {
            if byte == b'\r' || byte == b'\n' && !followsCarriageReturn {
                line += 1;
                column = 1;
            } else if byte != b'\n' {
                column += 1;
            }
            followsCarriageReturn = byte == b'\r';
        }
        offset = start;
        writeln!(
            stream,
            "{path}:{line}:{column}: warning: {} [{}]",
            finding.message, finding.ruleID
        )?;
    }
    Ok(u8::from(!findings.is_empty()))
}

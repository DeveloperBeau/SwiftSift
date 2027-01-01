use crate::{Coordinates::Position, Diagnostics};
use Entities::{BoundaryRule, Finding};
use std::io::{self, Write};

pub(super) struct RuleReporter<'a> {
    rule: Option<BoundaryRule>,
    isJSON: bool,
    hasRows: bool,
    output: &'a mut dyn Write,
    diagnostics: &'a mut dyn Write,
}

impl<'a> RuleReporter<'a> {
    pub(super) fn new(
        rule: Option<BoundaryRule>,
        isJSON: bool,
        output: &'a mut dyn Write,
        diagnostics: &'a mut dyn Write,
    ) -> Self {
        Self {
            rule,
            isJSON,
            hasRows: false,
            output,
            diagnostics,
        }
    }

    pub(super) fn failure(
        &mut self,
        path: &str,
        position: Option<Position>,
        reason: &str,
    ) -> io::Result<()> {
        if let Some(position) = position {
            writeln!(
                self.diagnostics,
                "{path}:{}:{}: error: {reason}",
                position.line, position.column
            )?;
        } else {
            writeln!(self.diagnostics, "{path}: error: {reason}")?;
        }
        self.diagnostics.flush()
    }

    pub(super) fn report(
        &mut self,
        path: &str,
        source: &str,
        findings: &[Finding],
    ) -> io::Result<u8> {
        if findings.is_empty() {
            return Ok(0);
        }
        let Some(rule) = self.rule else {
            let status = Diagnostics::report(self.diagnostics, path, source, findings)?;
            self.diagnostics.flush()?;
            return Ok(status);
        };
        let title = rule.title();
        let mut position = Position::start();
        for finding in findings {
            position.advance(source, finding.span.start());
            let line = position.line;
            let reason = &finding.message;
            let name = &finding.ruleID;
            if self.isJSON {
                self.output
                    .write_all(if self.hasRows { b"," } else { b"[" })?;
                self.hasRows = true;
                write!(self.output, "{{\"file\":")?;
                quoted(self.output, path)?;
                write!(self.output, ",\"line\":{line},\"reason\":")?;
                quoted(self.output, reason)?;
                self.output.write_all(b",\"rule_id\":")?;
                quoted(self.output, name)?;
                if let Some(title) = title {
                    self.output
                        .write_all(b",\"character\":null,\"severity\":\"Warning\",\"type\":")?;
                    quoted(self.output, title)?;
                }
                self.output.write_all(b"}")?;
            } else if let Some(title) = title {
                writeln!(
                    self.output,
                    "{path}:{line}:1: warning: {title} Violation: {reason} ({name})"
                )?;
            } else {
                writeln!(
                    self.diagnostics,
                    "{path}:{line}:1: error: ({name}) {reason}"
                )?;
            }
        }
        if self.isJSON || title.is_some() {
            self.output.flush()?;
        } else {
            self.diagnostics.flush()?;
        }
        Ok(u8::from(title.is_none()))
    }

    pub(super) fn finish(&mut self, status: u8) -> io::Result<u8> {
        if self.isJSON {
            self.output
                .write_all(if self.hasRows { b"]\n" } else { b"[]\n" })?;
            self.output.flush()?;
            if status == 1 {
                writeln!(self.diagnostics, "Source input did not pass lint check.")?;
                self.diagnostics.flush()?;
            }
        }
        Ok(status)
    }
}

// Copy UTF-8 runs verbatim. Only JSON delimiters and control bytes require escapes.
fn quoted(stream: &mut dyn Write, value: &str) -> io::Result<()> {
    stream.write_all(b"\"")?;
    let mut start = 0;
    for (index, byte) in value.bytes().enumerate() {
        if byte < 32 || matches!(byte, b'"' | b'\\') {
            stream.write_all(&value.as_bytes()[start..index])?;
            match byte {
                b'"' => stream.write_all(b"\\\"")?,
                b'\\' => stream.write_all(b"\\\\")?,
                _ => write!(stream, "\\u{byte:04x}")?,
            }
            start = index + 1;
        }
    }
    stream.write_all(&value.as_bytes()[start..])?;
    stream.write_all(b"\"")
}

#[cfg(test)]
mod Tests {
    use super::quoted;

    #[test]
    fn everyJSONControlAndDelimiterEscapesWithoutChangingAdjacentUnicode() {
        for byte in 0u8..=31 {
            let mut actual = Vec::new();
            quoted(&mut actual, &format!("π{}\"\\💡", char::from(byte))).unwrap();
            let expected = format!("\"π\\u00{byte:02x}\\\"\\\\💡\"");
            assert_eq!(actual, expected.as_bytes());
        }
        let mut empty = Vec::new();
        quoted(&mut empty, "").unwrap();
        assert_eq!(empty, b"\"\"");
    }
}

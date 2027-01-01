use crate::{SourceReading, SourceWriting};
use Entities::{Finding, Span};

#[derive(Debug, Eq, PartialEq)]
pub(super) struct CapturedSource {
    pub(super) path: String,
    pub(super) source: String,
}

impl CapturedSource {
    pub(super) fn read(path: &str, reader: &dyn SourceReading) -> Result<Self, String> {
        let source = reader.read(path)?;
        Ok(Self {
            path: path.to_owned(),
            source,
        })
    }

    pub(super) fn differsFrom(&self, replacement: &str) -> bool {
        self.source != replacement
    }

    pub(super) fn writeChanges(
        self,
        writer: &dyn SourceWriting,
        replacement: &str,
    ) -> Result<bool, String> {
        if !self.differsFrom(replacement) {
            return Ok(false);
        }
        writer.replace(&self.path, &self.source, replacement)?;
        Ok(true)
    }
}

pub(super) fn validate(
    source: &str,
    findings: &[Finding],
    edits: impl Iterator<Item = Span>,
) -> Result<(), String> {
    for span in findings.iter().map(|finding| finding.span).chain(edits) {
        if span.text(source).is_none() {
            return Err("Invalid source range".into());
        }
    }
    Ok(())
}

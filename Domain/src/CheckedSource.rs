use crate::{Checking, SourceReading, SourceWriting};
use Entities::Analysis;

/// An analysis bound to the original path and contents for a single write attempt.
#[derive(Debug, Eq, PartialEq)]
pub struct CheckedSource {
    path: String,
    source: String,
    analysis: Analysis,
}

impl CheckedSource {
    /// Reads and checks one file, rejecting any range outside the captured source.
    pub fn read(
        path: &str,
        reader: &dyn SourceReading,
        checker: &dyn Checking,
    ) -> Result<Self, String> {
        let source = reader.read(path)?;
        let analysis = checker.check(&source)?;
        for span in analysis
            .findings
            .iter()
            .map(|finding| finding.span)
            .chain(analysis.edits.iter().map(|edit| edit.span))
        {
            if span.text(&source).is_none() {
                return Err("Invalid source range".into());
            }
        }
        Ok(Self {
            path: path.to_owned(),
            source,
            analysis,
        })
    }

    /// The original unmodified source.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The findings and proposed changes in original coordinates.
    pub fn analysis(&self) -> &Analysis {
        &self.analysis
    }

    /// Attempts a verified replacement once and reports whether bytes changed.
    pub fn writeChanges(
        self,
        writer: &dyn SourceWriting,
        replacement: &str,
    ) -> Result<bool, String> {
        if self.source == replacement {
            return Ok(false);
        }
        writer.replace(&self.path, &self.source, replacement)?;
        Ok(true)
    }
}

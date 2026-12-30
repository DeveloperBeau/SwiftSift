use crate::Capture::{self, CapturedSource};
use crate::{Checking, SourceReading, SourceWriting};
use Entities::Analysis;

/// An analysis bound to the original path and contents for a single write attempt.
#[derive(Debug, Eq, PartialEq)]
pub struct CheckedSource {
    original: CapturedSource,
    analysis: Analysis,
}

impl CheckedSource {
    /// Reads and checks one file, rejecting any range outside the captured source.
    pub fn read(
        path: &str,
        reader: &dyn SourceReading,
        checker: &dyn Checking,
    ) -> Result<Self, String> {
        let original = CapturedSource::read(path, reader)?;
        let analysis = checker.check(&original.source)?;
        Capture::validate(
            &original.source,
            &analysis.findings,
            analysis.edits.iter().map(|edit| edit.span),
        )?;
        Ok(Self { original, analysis })
    }

    /// The original unmodified source.
    pub fn source(&self) -> &str {
        &self.original.source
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
        self.original.writeChanges(writer, replacement)
    }
}

use crate::Capture::{self, CapturedSource};
use crate::{Revising, SourceReading, SourceWriting};
use Entities::Revision;

/// A verified revision bound to the file and exact original contents it came from.
#[derive(Debug, Eq, PartialEq)]
pub struct RevisedSource {
    original: CapturedSource,
    revision: Revision,
}

impl RevisedSource {
    /// Reads one path and validates the report against the verified output.
    pub fn read(
        path: &str,
        reader: &dyn SourceReading,
        reviser: &dyn Revising,
    ) -> Result<Self, String> {
        let original = CapturedSource::read(path, reader)?;
        let revision = reviser.revision(&original.source)?;
        Capture::validate(&revision.source, &revision.findings, std::iter::empty())?;
        Ok(Self { original, revision })
    }

    /// The path supplied when this revision was verified.
    pub fn path(&self) -> &str {
        &self.original.path
    }

    /// The exact bytes read before verification.
    pub fn original(&self) -> &str {
        &self.original.source
    }

    /// The verified text and its remaining diagnostics.
    pub fn revision(&self) -> &Revision {
        &self.revision
    }

    /// Whether publication would change the captured source.
    pub fn hasChanges(&self) -> bool {
        self.original.differsFrom(&self.revision.source)
    }

    /// Publishes changed bytes once and returns the report only on success.
    pub fn writeChanges(self, writer: &dyn SourceWriting) -> Result<Revision, String> {
        self.original.writeChanges(writer, &self.revision.source)?;
        Ok(self.revision)
    }
}

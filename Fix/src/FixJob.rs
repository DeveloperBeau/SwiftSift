use Domain::{RevisedSource, Revising, SourceReading, SourceWriting};
use Entities::Revision;

/// A job that verifies a source revision before publishing it.
pub struct FixJob<'a> {
    reader: &'a dyn SourceReading,
    reviser: &'a dyn Revising,
    writer: &'a dyn SourceWriting,
}

impl<'a> FixJob<'a> {
    /// Creates a correction job with explicit reading, verification and writing dependencies.
    pub fn new(
        reader: &'a dyn SourceReading,
        reviser: &'a dyn Revising,
        writer: &'a dyn SourceWriting,
    ) -> Self {
        Self {
            reader,
            reviser,
            writer,
        }
    }

    /// Verifies one revision for immediate or grouped publication.
    pub fn prepare(&self, path: &str) -> Result<RevisedSource, String> {
        RevisedSource::read(path, self.reader, self.reviser)
    }

    /// Corrects one file and returns the verified text and remaining findings.
    pub fn run(&self, path: &str) -> Result<Revision, String> {
        self.prepare(path)?.writeChanges(self.writer)
    }
}

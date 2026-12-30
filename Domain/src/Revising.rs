use Entities::Revision;

/// A capability that verifies a complete correction without writing.
pub trait Revising {
    /// Returns stable text with diagnostics in output coordinates or rejects the revision.
    fn revision(&self, source: &str) -> Result<Revision, String>;
}

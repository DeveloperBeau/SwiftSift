/// A capability that replaces a source only while its original bytes still match.
pub trait SourceWriting {
    /// Writes a replacement or reports a failure without overwriting a changed revision.
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String>;
}

use crate::ReplacementGrouping;

/// A capability that replaces a source only while its original bytes still match.
pub trait SourceWriting {
    /// Writes a replacement or reports a failure without overwriting a changed revision.
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String>;

    /// Starts a group for up to the requested number of paths if the protected file can be preserved.
    fn startGroup(
        &self,
        fileCount: usize,
        protected: Option<&str>,
    ) -> Option<Box<dyn ReplacementGrouping + '_>> {
        let _ = (fileCount, protected);
        None
    }

    /// Replaces a matching revision only when the protected path refers to a different file.
    fn replaceDistinct(
        &self,
        path: &str,
        original: &str,
        replacement: &str,
        protected: &str,
    ) -> Result<(), String> {
        let _ = (path, original, replacement, protected);
        Err(crate::CannotVerifyIdentity.into())
    }
}

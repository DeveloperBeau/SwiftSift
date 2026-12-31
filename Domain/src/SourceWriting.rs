/// A capability that replaces a source only while its original bytes still match.
pub trait SourceWriting {
    /// Writes a replacement or reports a failure without overwriting a changed revision.
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String>;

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

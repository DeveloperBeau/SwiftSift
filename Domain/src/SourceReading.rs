/// A capability that reads source files without text normalization.
pub trait SourceReading {
    /// Reads one explicit path and fails on inaccessible or invalid UTF-8 input.
    fn read(&self, path: &str) -> Result<String, String>;

    /// Reads a source only when it is a different file from the protected path.
    fn readDistinct(&self, path: &str, protected: &str) -> Result<String, String> {
        let _ = (path, protected);
        Err(crate::CannotVerifyIdentity.into())
    }
}

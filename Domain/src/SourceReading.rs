/// A capability that reads source files without text normalization.
pub trait SourceReading {
    /// Reads one explicit path and fails on inaccessible or invalid UTF-8 input.
    fn read(&self, path: &str) -> Result<String, String>;
}

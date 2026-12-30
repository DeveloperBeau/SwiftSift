use Entities::Analysis;

/// A capability that inspects an exact UTF-8 source revision without writing.
pub trait Checking {
    /// Returns diagnostics and original byte ranges or an error for incomplete analysis.
    fn check(&self, source: &str) -> Result<Analysis, String>;
}

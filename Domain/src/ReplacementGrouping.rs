use crate::RevisedSource;

/// A bounded group of verified replacements that publishes files in input order.
pub trait ReplacementGrouping {
    /// Indicates whether earlier replacements must finish before the next source is read.
    fn requiresFlushBefore(&self, path: &str) -> bool;

    /// Indicates whether the verified change would exceed the remaining byte budget.
    fn requiresFlushFor(&self, source: &RevisedSource) -> bool;

    /// Retains a verified change for publication without replacing the source.
    fn stage(&mut self, source: RevisedSource) -> Result<(), String>;

    /// Publishes pending files in order and discards the remaining files if reporting fails.
    fn finish(&mut self, reportFailure: &mut dyn FnMut(&str, &str) -> bool);
}

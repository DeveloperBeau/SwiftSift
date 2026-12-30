use crate::Span;

/// A proposed replacement in the original source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edit {
    /// The rule that proposed this change.
    pub ruleID: String,
    /// The bytes to replace or the insertion point.
    pub span: Span,
    /// The exact text to insert, empty for a deletion.
    pub replacement: String,
}

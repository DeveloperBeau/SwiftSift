use crate::Span;

/// A rule diagnostic within one source revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    /// The rule that reported the problem.
    pub ruleID: String,
    /// The affected source bytes.
    pub span: Span,
    /// The explanation for the developer.
    pub message: String,
}

use crate::{Analysis, Statement, Token};

/// A complete scan, parse and rule result for the same source revision.
#[derive(Debug, Eq, PartialEq)]
pub struct Inspection {
    /// The complete stream including comments and whitespace.
    pub tokens: Vec<Token>,
    /// The parsed declarations and region boundaries in source order.
    pub statements: Vec<Statement>,
    /// The reported findings and proposed edits.
    pub analysis: Analysis,
}

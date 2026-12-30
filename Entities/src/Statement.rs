use crate::{AssignmentSeparator, Span};

/// A top-level Swift declaration or region boundary in one source revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Statement {
    /// A simple binding outside a conditional region.
    binding {
        /// The assignment sign and its adjacent horizontal whitespace.
        separator: AssignmentSeparator,
    },
    /// An unconditional import of a single module.
    plainImport {
        /// The module name without leading or trailing trivia.
        module: Span,
    },
    /// A conditional region that separates unconditional declarations.
    boundary,
}

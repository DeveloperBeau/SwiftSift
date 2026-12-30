//! Source coordinates and values shared by Swift checks.
#[path = "Analysis.rs"]
mod Analyses;
#[path = "Edit.rs"]
mod Changes;
#[path = "Finding.rs"]
mod Diagnostics;
#[path = "TokenKind.rs"]
mod Kinds;
#[path = "Span.rs"]
mod Locations;
#[path = "AssignmentSeparator.rs"]
mod Separators;
#[path = "Statement.rs"]
mod Statements;
#[path = "Token.rs"]
mod Tokens;

pub use crate::Analyses::Analysis;
pub use crate::Changes::Edit;
pub use crate::Diagnostics::Finding;
pub use crate::Kinds::TokenKind;
pub use crate::Locations::Span;
pub use crate::Separators::AssignmentSeparator;
pub use crate::Statements::Statement;
pub use crate::Tokens::Token;

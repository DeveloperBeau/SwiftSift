//! Source coordinates and values shared by Swift checks.
#[path = "Analysis.rs"]
mod Analyses;
#[path = "BoundaryRule.rs"]
mod Boundaries;
#[path = "Edit.rs"]
mod Changes;
#[path = "Finding.rs"]
mod Diagnostics;
#[path = "SyntaxFailure.rs"]
mod Failures;
#[path = "DiagnosticRule.rs"]
mod Indicators;
#[path = "Inspection.rs"]
mod Inspections;
#[path = "TokenKind.rs"]
mod Kinds;
#[path = "Span.rs"]
mod Locations;
#[path = "Revision.rs"]
mod Revisions;
#[path = "AssignmentSeparator.rs"]
mod Separators;
#[path = "Statement.rs"]
mod Statements;
#[path = "Token.rs"]
mod Tokens;

pub use crate::Analyses::Analysis;
pub use crate::Boundaries::BoundaryRule;
pub use crate::Changes::Edit;
pub use crate::Diagnostics::Finding;
pub use crate::Failures::SyntaxFailure;
pub use crate::Indicators::DiagnosticRule;
pub use crate::Inspections::Inspection;
pub use crate::Kinds::TokenKind;
pub use crate::Locations::Span;
pub use crate::Revisions::Revision;
pub use crate::Separators::AssignmentSeparator;
pub use crate::Statements::Statement;
pub use crate::Tokens::Token;

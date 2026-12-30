//! Read-only analysis of declarations from one checked source revision.
mod AssignmentSpacing;
#[path = "DuplicateImports.rs"]
mod Imports;
#[path = "Rules.rs"]
mod Inspection;

pub use crate::Inspection::Rules;

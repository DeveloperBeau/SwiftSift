//! Read-only analysis of file boundaries and declarations from one checked source revision.
mod AssignmentSpacing;
mod Boundaries;
#[path = "DuplicateImports.rs"]
mod Imports;
#[path = "Rules.rs"]
mod Inspection;

pub use crate::Inspection::Rules;

//! Verification of proposed edits against Swift source and a second analysis.
mod Boundaries;
#[path = "EditPlanner.rs"]
mod Planning;
#[path = "Inspecting.rs"]
mod Scanning;
mod Verification;

pub use crate::Planning::EditPlanner;
pub use crate::Scanning::Inspecting;

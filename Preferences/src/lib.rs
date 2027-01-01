//! Native SwiftSift rule selection and precedence for schema 1 profiles.
#[path = "Reader.rs"]
mod Document;
#[cfg(test)]
mod Examples;
#[path = "Selection.rs"]
mod Profiles;
mod Registry;
#[path = "SeveritySetting.rs"]
mod Severities;

pub use crate::Profiles::Selection;
pub use crate::Severities::SeveritySetting;

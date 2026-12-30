//! Native SwiftSift rule selection and precedence for schema 1 profiles.
#[path = "Reader.rs"]
mod Document;
#[path = "Selection.rs"]
mod Profiles;
mod Registry;

pub use crate::Profiles::Selection;

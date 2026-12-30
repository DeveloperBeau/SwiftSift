//! A read-only check of one explicit source file.
#[path = "CheckJob.rs"]
mod Jobs;

pub use crate::Jobs::CheckJob;

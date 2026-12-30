//! Interfaces for checking and replacing a single source revision.
#[path = "CheckedSource.rs"]
mod CheckedSources;
#[path = "Checking.rs"]
mod Checks;
#[path = "SourceReading.rs"]
mod Readers;
#[path = "SourceWriting.rs"]
mod Writers;

pub use crate::CheckedSources::CheckedSource;
pub use crate::Checks::Checking;
pub use crate::Readers::SourceReading;
pub use crate::Writers::SourceWriting;

//! Interfaces for checking and replacing a single source revision.
#[path = "CapturedSource.rs"]
mod Capture;
#[path = "CheckedSource.rs"]
mod CheckedSources;
#[path = "Checking.rs"]
mod Checks;
#[path = "ReplacementGrouping.rs"]
mod Groups;
#[path = "SourceReading.rs"]
mod Readers;
#[path = "RevisedSource.rs"]
mod RevisedSources;
#[path = "Revising.rs"]
mod Revisions;
#[path = "SourceWriting.rs"]
mod Writers;

pub use crate::CheckedSources::CheckedSource;
pub use crate::Checks::Checking;
pub use crate::Groups::ReplacementGrouping;
pub use crate::Readers::SourceReading;
pub use crate::RevisedSources::RevisedSource;
pub use crate::Revisions::Revising;
pub use crate::Writers::SourceWriting;

// An adapter without an identity check must never retry the request without protection.
const CannotVerifyIdentity: &str = "Cannot verify separate file identities";

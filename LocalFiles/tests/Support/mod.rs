#[path = "Disk.rs"]
mod Drives;
#[path = "Fault.rs"]
mod Failures;
#[path = "Handle.rs"]
mod Handles;

pub use Drives::Disk;
pub use Failures::Fault;

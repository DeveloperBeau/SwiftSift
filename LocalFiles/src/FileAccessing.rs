use crate::FileMetadata;
use std::path::Path;

/// A boundary for local file handles and directory entries.
pub trait FileAccessing {
    /// A live file descriptor that releases any lock when dropped.
    type Handle;
    /// Inspects an entry without following a final symbolic link.
    fn entry(&self, path: &Path) -> Result<FileMetadata, String>;
    /// Describes an open file independently of its directory entry.
    fn metadata(&self, file: &Self::Handle) -> Result<FileMetadata, String>;
    /// Opens an existing file without truncation and requests write access for a replacement.
    fn open(&self, path: &Path, willReplace: bool) -> Result<Self::Handle, String>;
    /// Tries to acquire an exclusive lock without waiting.
    fn lock(&self, file: &Self::Handle) -> Result<(), String>;
    /// Returns at most the requested bytes from the beginning of the file.
    fn bytes(&self, file: &mut Self::Handle, limit: u64) -> Result<Vec<u8>, String>;
    /// Exclusively creates a private file or returns no handle for an existing name.
    fn create(&self, path: &Path) -> Result<Option<Self::Handle>, String>;
    /// Writes all replacement bytes to the new handle.
    fn write(&self, file: &mut Self::Handle, source: &str) -> Result<(), String>;
    /// Restores the target's Unix access bits.
    fn setMode(&self, file: &Self::Handle, mode: u32) -> Result<(), String>;
    /// Flushes file data and metadata before publication.
    fn synchronize(&self, file: &Self::Handle) -> Result<(), String>;
    /// Replaces a target using one same-directory rename.
    fn publish(&self, temporary: &Path, target: &Path) -> Result<(), String>;
    /// Removes a temporary file owned by this operation.
    fn remove(&self, path: &Path) -> Result<(), String>;
}

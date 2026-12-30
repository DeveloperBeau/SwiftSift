use crate::{FileAccessing, FileMetadata};
use std::fs::{self, File, Metadata, OpenOptions, Permissions};
use std::io::{ErrorKind, Read, Seek, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// The local Unix file operations used for source files.
pub struct SystemFiles;

// O_NOFOLLOW rejects a final symlink. O_NONBLOCK keeps a swapped pipe from blocking open.
fn openFlags(system: &str, architecture: &str) -> Result<i32, String> {
    match (system, architecture) {
        ("macos", _) => Ok(0x100 | 0x4),
        ("linux", "x86_64") => Ok(0o400000 | 0o4000),
        ("linux", "aarch64") => Ok(0o100000 | 0o4000),
        _ => Err("Unsupported platform for guarded file access".into()),
    }
}

fn readBytes(file: &mut (impl Read + Seek), limit: u64) -> Result<Vec<u8>, String> {
    file.rewind().map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(usize::try_from(limit).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    Read::take(file, limit)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

fn describe(metadata: Metadata) -> FileMetadata {
    FileMetadata {
        device: metadata.dev(),
        number: metadata.ino(),
        links: metadata.nlink(),
        owner: metadata.uid(),
        group: metadata.gid(),
        mode: metadata.mode() & 0o7777,
        length: metadata.len(),
        modified: (metadata.mtime(), metadata.mtime_nsec()),
        changed: (metadata.ctime(), metadata.ctime_nsec()),
        isRegular: metadata.is_file(),
    }
}

impl FileAccessing for SystemFiles {
    type Handle = File;

    fn entry(&self, path: &Path) -> Result<FileMetadata, String> {
        fs::symlink_metadata(path)
            .map(describe)
            .map_err(|error| error.to_string())
    }

    fn metadata(&self, file: &File) -> Result<FileMetadata, String> {
        file.metadata()
            .map(describe)
            .map_err(|error| error.to_string())
    }

    fn open(&self, path: &Path, willReplace: bool) -> Result<File, String> {
        OpenOptions::new()
            .custom_flags(openFlags(std::env::consts::OS, std::env::consts::ARCH)?)
            .read(true)
            .write(willReplace)
            .open(path)
            .map_err(|error| error.to_string())
    }

    fn lock(&self, file: &File) -> Result<(), String> {
        file.try_lock().map_err(|error| error.to_string())
    }

    fn bytes(&self, file: &mut File, limit: u64) -> Result<Vec<u8>, String> {
        readBytes(file, limit)
    }

    fn create(&self, path: &Path) -> Result<Option<File>, String> {
        match OpenOptions::new()
            .read(true)
            .write(true)
            .mode(0o600)
            .create_new(true)
            .open(path)
        {
            Ok(file) => Ok(Some(file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn write(&self, file: &mut File, source: &str) -> Result<(), String> {
        file.write_all(source.as_bytes())
            .map_err(|error| error.to_string())
    }

    fn setMode(&self, file: &File, mode: u32) -> Result<(), String> {
        file.set_permissions(Permissions::from_mode(mode))
            .map_err(|error| error.to_string())
    }

    fn synchronize(&self, file: &File) -> Result<(), String> {
        file.sync_all().map_err(|error| error.to_string())
    }

    fn publish(&self, temporary: &Path, target: &Path) -> Result<(), String> {
        fs::rename(temporary, target).map_err(|error| error.to_string())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        fs::remove_file(path).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{openFlags, readBytes};
    use std::io::Cursor;

    #[test]
    fn noFollowAndNonblockingOptionsMatchEachSupportedABI() {
        for (system, architecture, expected) in [
            ("macos", "aarch64", 260),
            ("macos", "x86_64", 260),
            ("linux", "x86_64", 133120),
            ("linux", "aarch64", 34816),
        ] {
            assert_eq!(openFlags(system, architecture), Ok(expected));
        }
        for (system, architecture) in [
            ("linux", "mips"),
            ("android", "aarch64"),
            ("unknown", "x86_64"),
        ] {
            assert_eq!(
                openFlags(system, architecture).unwrap_err(),
                "Unsupported platform for guarded file access"
            );
        }
    }

    #[test]
    fn everyBoundedReadStartsAtZeroAndStopsAtItsLimitOrEOF() {
        let mut input = Cursor::new([0, 1, 2, 3, 255]);
        for (limit, expected) in [
            (2, &[0, 1][..]),
            (1, &[0]),
            (0, &[]),
            (8, &[0, 1, 2, 3, 255]),
            (3, &[0, 1, 2]),
        ] {
            assert_eq!(readBytes(&mut input, limit).unwrap(), expected);
        }
        assert!(readBytes(&mut input, u64::MAX).is_err());
    }
}

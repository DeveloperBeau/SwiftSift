use crate::Access::FileLimit;
use crate::{FileAccessing, FileMetadata};
use std::fs::{self, File, Metadata, OpenOptions, Permissions};
use std::io::{ErrorKind, Read, Seek, Write};
use std::os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt, PermissionsExt};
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

// Darwin O_SYNC requests file integrity completion for each write.
fn synchronousFlag(system: &str) -> Option<i32> {
    match system {
        "macos" => Some(0x0080),
        _ => None,
    }
}

// Measure available descriptors once, before staging. Keep the probes alive together
// and close them before opening any sources. A restricted directory falls back to serial work.
fn capacity<T>(
    system: &str,
    fileCount: usize,
    open: impl FnOnce() -> std::io::Result<T>,
    mut duplicate: impl FnMut(&T) -> std::io::Result<T>,
) -> usize {
    if fileCount < 2 || synchronousFlag(system).is_none() {
        return 0;
    }
    let Ok(first) = open() else { return 0 };
    let limit = fileCount.min(FileLimit) * 2;
    let mut handles = Vec::with_capacity(limit);
    handles.push(first);
    while handles.len() < limit {
        let Ok(next) = duplicate(&handles[0]) else {
            break;
        };
        handles.push(next);
    }
    handles.len() / 2
}

fn finishWrite(
    isSynchronous: bool,
    source: &str,
    readFirst: impl FnOnce() -> Result<u8, String>,
    repeatByte: impl FnOnce(u8, u64) -> Result<(), String>,
    synchronize: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    // A synchronous write after chmod covers the final permissions.
    // With no byte to repeat, flush the empty file directly.
    if isSynchronous && let Some(first) = source.as_bytes().first() {
        if readFirst()? != *first {
            return Err("File contents changed".into());
        }
        repeatByte(*first, 0)
    } else {
        synchronize()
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
            .custom_flags(synchronousFlag(std::env::consts::OS).unwrap_or(0))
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

    fn groupCapacity(&self, fileCount: usize) -> usize {
        capacity(
            std::env::consts::OS,
            fileCount,
            || File::open("."),
            File::try_clone,
        )
    }

    fn synchronizeForGroup(&self, file: &File, source: &str) -> Result<(), String> {
        finishWrite(
            synchronousFlag(std::env::consts::OS).is_some(),
            source,
            || {
                let mut byte = [0];
                file.read_exact_at(&mut byte, 0)
                    .map_err(|error| error.to_string())?;
                Ok(byte[0])
            },
            |first, offset| {
                file.write_all_at(&[first], offset)
                    .map_err(|error| error.to_string())
            },
            || self.synchronize(file),
        )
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
    use super::{capacity, finishWrite, openFlags, readBytes, synchronousFlag};
    use std::io::Cursor;

    #[test]
    fn descriptorProbesCountCompletePairsAndCloseBeforeStaging() {
        use std::cell::Cell;
        struct Probe<'a>(&'a Cell<usize>);
        impl Drop for Probe<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() - 1);
            }
        }

        for (system, fileCount, available, pairs, attempts) in [
            ("linux", 16, 200, 0, 0),
            ("macos", 0, 200, 0, 0),
            ("macos", 1, 200, 0, 0),
            ("macos", 2, 200, 2, 4),
            ("macos", 4, 0, 0, 1),
            ("macos", 4, 1, 0, 2),
            ("macos", 4, 3, 1, 4),
            ("macos", 4, 4, 2, 5),
            ("macos", 256, 61, 30, 62),
            ("macos", 256, 125, 62, 126),
            ("macos", 256, 127, 63, 128),
            ("macos", 64, 128, 64, 128),
            ("macos", 256, 511, 255, 512),
            ("macos", 256, 512, 256, 512),
            ("macos", usize::MAX, 900, 256, 512),
            ("unknown", 9, 64, 0, 0),
        ] {
            let live = Cell::new(0);
            let calls = Cell::new(0);
            let acquire = || {
                calls.set(calls.get() + 1);
                if live.get() >= available {
                    return Err(std::io::Error::other("No descriptor"));
                }
                live.set(live.get() + 1);
                Ok(Probe(&live))
            };
            let limit = capacity(system, fileCount, acquire, |_| acquire());
            assert_eq!(limit, pairs, "{system} available {available}");
            assert_eq!(calls.get(), attempts);
            assert_eq!(live.get(), 0);
        }
    }

    #[test]
    fn onlyDarwinUsesSynchronousTemporaryWritesForGrouping() {
        for (system, flag) in [
            ("macos", Some(128)),
            ("linux", None),
            ("windows", None),
            ("macOS", None),
            ("", None),
            ("macos", Some(128)),
        ] {
            assert_eq!(synchronousFlag(system), flag);
        }
    }

    #[test]
    fn synchronizationIncludesMetadataAfterTheModeChangeEvenForAnEmptyFile() {
        use std::cell::RefCell;
        for (enabled, source, first) in [
            (true, "éA", Some((195, 0))),
            (false, "xyz", None),
            (true, "", None),
            (true, "A", Some((65, 0))),
            (true, "\u{feff}let x=1", Some((239, 0))),
            (false, "", None),
            (true, "🙂", Some((240, 0))),
        ] {
            for fails in [false, true, false] {
                let events = RefCell::new(vec![]);
                let result = finishWrite(
                    enabled,
                    source,
                    || Ok(first.expect("Unexpected read").0),
                    |byte, at| {
                        events.borrow_mut().push(Some((byte, at)));
                        if fails {
                            Err("Data error".into())
                        } else {
                            Ok(())
                        }
                    },
                    || {
                        events.borrow_mut().push(None);
                        if fails {
                            Err("Sync error".into())
                        } else {
                            Ok(())
                        }
                    },
                );
                assert_eq!(*events.borrow(), [first]);
                let expected = match (fails, first) {
                    (false, _) => Ok(()),
                    (true, None) => Err("Sync error".into()),
                    (true, Some(_)) => Err("Data error".into()),
                };
                assert_eq!(result, expected);
            }
        }
    }

    #[test]
    fn aChangedOrUnreadableFirstByteCannotBeHiddenByAnotherWrite() {
        for (read, expected) in [
            (Ok(b'x'), "File contents changed"),
            (Err("Short read".into()), "Short read"),
            (Ok(0), "File contents changed"),
        ] {
            let result = finishWrite(
                true,
                "let x = 1",
                || read,
                |_, _| Err("Overwrote stale bytes".into()),
                || Err("Unexpected flush".into()),
            );
            assert_eq!(result, Err(expected.into()));
        }
    }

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

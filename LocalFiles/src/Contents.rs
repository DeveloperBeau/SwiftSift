use crate::{FileAccessing, FileMetadata};
use std::path::Path;

pub(super) fn open<F: FileAccessing>(
    files: &F,
    path: &Path,
    willReplace: bool,
    protected: Option<&str>,
) -> Result<(F::Handle, FileMetadata), String> {
    let metadata = files.entry(path)?;
    if !metadata.isRegular {
        return Err("Expected a regular source file".into());
    }
    requireDistinct(files, metadata, protected)?;
    let file = files.open(path, willReplace)?;
    if willReplace {
        files.lock(&file)?;
    }
    if files.metadata(&file)? != metadata {
        return Err("Source changed while opening".into());
    }
    Ok((file, metadata))
}

pub(super) fn read<F: FileAccessing>(
    files: &F,
    path: &Path,
    file: &mut F::Handle,
    expected: FileMetadata,
) -> Result<Vec<u8>, String> {
    let limit = expected
        .length
        .checked_add(1)
        .filter(|&length| length <= isize::MAX as u64)
        .ok_or("Source length exceeds addressable memory")?;
    let bytes = files.bytes(file, limit)?;
    if bytes.len() as u64 != expected.length
        || files.metadata(file)? != expected
        || files.entry(path)? != expected
    {
        return Err("File changed while reading".into());
    }
    Ok(bytes)
}

/// Rejects an inaccessible, nonregular or aliased protected entry.
pub(super) fn requireDistinct<F: FileAccessing>(
    files: &F,
    source: FileMetadata,
    protected: Option<&str>,
) -> Result<(), String> {
    if let Some(path) = protected {
        let other = files
            .entry(Path::new(path))
            .map_err(|reason| format!("Cannot inspect protected file: {reason}"))?;
        if !other.isRegular {
            return Err("Expected a regular protected file".into());
        }
        if source.identifies(other) {
            return Err("The source and protected file are the same".into());
        }
    }
    Ok(())
}

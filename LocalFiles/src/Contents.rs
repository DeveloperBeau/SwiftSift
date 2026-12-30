use crate::{FileAccessing, FileMetadata};
use std::path::Path;

pub(super) fn open<F: FileAccessing>(
    files: &F,
    path: &Path,
    willReplace: bool,
) -> Result<(F::Handle, FileMetadata), String> {
    let metadata = files.entry(path)?;
    if !metadata.isRegular {
        return Err("Expected a regular source file".into());
    }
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

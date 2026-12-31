use crate::{Contents, FileAccessing, FileMetadata};
use Domain::SourceWriting;
use std::path::{Path, PathBuf};

/// A writer that verifies the captured source before publishing a replacement.
pub struct FileWriter<'a, F> {
    files: &'a F,
}

impl<'a, F: FileAccessing> FileWriter<'a, F> {
    /// Creates a writer with an explicit file access boundary.
    pub fn new(files: &'a F) -> Self {
        Self { files }
    }

    fn temporary(&self, target: &Path) -> Result<(PathBuf, F::Handle), String> {
        for index in 0..64 {
            let path = target.with_file_name(format!(".sift-{index}.tmp"));
            if path == target {
                continue;
            }
            if let Some(file) = self.files.create(&path)? {
                return Ok((path, file));
            }
        }
        Err("No temporary file available".into())
    }

    fn discard(&self, path: &Path, file: &F::Handle) -> Result<(), String> {
        let handle = self.files.metadata(file)?;
        if !handle.identifies(self.files.entry(path)?) {
            return Err("Temporary file was replaced".into());
        }
        self.files.remove(path)
    }

    fn verify(
        &self,
        path: &Path,
        file: &mut F::Handle,
        metadata: FileMetadata,
        source: &str,
    ) -> Result<(), String> {
        if metadata.length != source.len() as u64
            || Contents::read(self.files, path, file, metadata)? != source.as_bytes()
        {
            return Err("File contents changed".into());
        }
        Ok(())
    }

    fn replaceSource(
        &self,
        path: &str,
        original: &str,
        replacement: &str,
        protected: Option<&str>,
    ) -> Result<(), String> {
        let target = Path::new(path);
        if target.file_name().is_none() {
            return Err("Expected a source file name".into());
        }
        let (mut locked, metadata) = Contents::open(self.files, target, true, protected)?;
        if metadata.links != 1 || metadata.mode & 0o7000 != 0 || metadata.mode & 0o222 == 0 {
            return Err("Expected a writable file with one link and no special mode bits".into());
        }
        self.verify(target, &mut locked, metadata, original)?;
        if original == replacement {
            return Contents::requireDistinct(self.files, metadata, protected);
        }
        let (path, mut staged) = self.temporary(target)?;
        let result = (|| {
            self.files.lock(&staged)?;
            let empty = self.files.metadata(&staged)?;
            if !empty.isRegular
                || empty.links != 1
                || empty.length != 0
                || !empty.hasSameOwnership(metadata)
                || empty.mode & !0o600 != 0
            {
                return Err("Expected a private temporary file with matching ownership".into());
            }
            self.files.write(&mut staged, replacement)?;
            self.files.setMode(&staged, metadata.mode)?;
            self.files.synchronize(&staged)?;
            let prepared = self.files.metadata(&staged)?;
            if !empty.identifies(prepared)
                || prepared.links != 1
                || !prepared.hasSameOwnership(metadata)
                || prepared.mode != metadata.mode
            {
                return Err("Cannot preserve file ownership or permissions".into());
            }
            self.verify(&path, &mut staged, prepared, replacement)?;
            self.verify(target, &mut locked, metadata, original)?;
            if self.files.entry(&path)? != prepared {
                return Err("Temporary file changed".into());
            }
            Contents::requireDistinct(self.files, metadata, protected)?;
            if self.files.entry(target)? != metadata {
                return Err("Source changed before replacement".into());
            }
            self.files.publish(&path, target)
        })();
        if let Err(failure) = result {
            if let Err(cleanup) = self.discard(&path, &staged) {
                return Err(format!("{failure}. Cleanup failed. {cleanup}"));
            }
            return Err(failure);
        }
        Ok(())
    }
}

impl<F: FileAccessing> SourceWriting for FileWriter<'_, F> {
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        self.replaceSource(path, original, replacement, None)
    }

    fn replaceDistinct(
        &self,
        path: &str,
        original: &str,
        replacement: &str,
        protected: &str,
    ) -> Result<(), String> {
        self.replaceSource(path, original, replacement, Some(protected))
    }
}

use crate::{Contents, FileAccessing, FileMetadata};
use Domain::{ReplacementGrouping, SourceWriting};
use std::path::{Path, PathBuf};

#[path = "WriteGroup.rs"]
mod Groups;

type StartGroup<F> = for<'a> fn(
    &'a FileWriter<'a, F>,
    usize,
    Option<&str>,
) -> Option<Box<dyn ReplacementGrouping + 'a>>;

/// A writer that verifies the captured source before publishing a replacement.
pub struct FileWriter<'a, F> {
    files: &'a F,
    start: Option<StartGroup<F>>,
}

struct Stage<'a, F: FileAccessing> {
    files: &'a F,
    locked: F::Handle,
    original: FileMetadata,
    path: PathBuf,
    staged: F::Handle,
    empty: FileMetadata,
    ownsPath: bool,
}

fn discard<F: FileAccessing>(files: &F, path: &Path, file: &F::Handle) -> Result<(), String> {
    let handle = files.metadata(file)?;
    if !handle.identifies(files.entry(path)?) {
        return Err("Temporary file was replaced".into());
    }
    files.remove(path)
}

fn withCleanup(failure: String, cleanup: Result<(), String>) -> String {
    match cleanup {
        Ok(()) => failure,
        Err(error) => format!("{failure}. Cleanup failed. {error}"),
    }
}

impl<F: FileAccessing> Stage<'_, F> {
    fn cancel(&mut self) -> Result<(), String> {
        if std::mem::take(&mut self.ownsPath) {
            discard(self.files, &self.path, &self.staged)?;
        }
        Ok(())
    }
}

impl<F: FileAccessing> Drop for Stage<'_, F> {
    fn drop(&mut self) {
        // An abandoned group must release its files even during unwinding.
        let _ = self.cancel();
    }
}

impl<'a, F: FileAccessing> FileWriter<'a, F> {
    /// Creates a writer with an explicit file access boundary.
    pub fn new(files: &'a F) -> Self {
        Self { files, start: None }
    }

    /// Creates a writer that can prepare independent files together on supported devices.
    pub fn forWorkspace(files: &'a F) -> Self
    where
        F: Sync,
        F::Handle: Send,
    {
        Self {
            files,
            start: Some(Groups::start),
        }
    }

    fn temporary(&self, target: &Path, slot: usize) -> Result<(PathBuf, F::Handle), String> {
        for index in 0..64 {
            let name = if slot == 0 {
                format!(".sift-{index}.tmp")
            } else {
                format!(".sift-{slot}-{index}.tmp")
            };
            let path = target.with_file_name(name);
            if path == target {
                continue;
            }
            if let Some(file) = self.files.create(&path)? {
                return Ok((path, file));
            }
        }
        Err("No temporary file available".into())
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

    fn prepare(
        &self,
        target: &Path,
        original: &str,
        replacement: &str,
        protected: Option<&str>,
        group: Option<(usize, FileMetadata)>,
    ) -> Result<Option<Stage<'a, F>>, String> {
        if target.file_name().is_none() {
            return Err("Expected a source file name".into());
        }
        let (mut locked, metadata) = Contents::open(self.files, target, true, protected)?;
        if group.is_some_and(|(_, expected)| metadata != expected) {
            return Err("File identity changed during staging".into());
        }
        if metadata.links != 1 || metadata.mode & 0o7000 != 0 || metadata.mode & 0o222 == 0 {
            return Err("Expected a writable file with one link and no special mode bits".into());
        }
        self.verify(target, &mut locked, metadata, original)?;
        if original == replacement {
            Contents::requireDistinct(self.files, metadata, protected)?;
            return Ok(None);
        }
        let (path, mut staged) = self.temporary(target, group.map_or(0, |(slot, _)| slot))?;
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
            if group.is_some()
                && (empty.device != metadata.device || self.files.entry(&path)? != empty)
            {
                return Err("Temporary identity changed during staging".into());
            }
            self.files.write(&mut staged, replacement)?;
            self.files.setMode(&staged, metadata.mode)?;
            Ok(empty)
        })();
        let empty =
            result.map_err(|error| withCleanup(error, discard(self.files, &path, &staged)))?;
        Ok(Some(Stage {
            files: self.files,
            locked,
            original: metadata,
            path,
            staged,
            empty,
            ownsPath: true,
        }))
    }

    fn publish(
        &self,
        mut stage: Stage<'_, F>,
        target: &Path,
        original: &str,
        replacement: &str,
        protected: Option<&str>,
        synchronization: Result<(), String>,
    ) -> Result<(), String> {
        let result = (|| {
            synchronization?;
            let prepared = self.files.metadata(&stage.staged)?;
            if !stage.empty.identifies(prepared)
                || prepared.links != 1
                || !prepared.hasSameOwnership(stage.original)
                || prepared.mode != stage.original.mode
            {
                return Err("Cannot preserve file ownership or permissions".into());
            }
            self.verify(&stage.path, &mut stage.staged, prepared, replacement)?;
            self.verify(target, &mut stage.locked, stage.original, original)?;
            if self.files.entry(&stage.path)? != prepared {
                return Err("Temporary file changed".into());
            }
            Contents::requireDistinct(self.files, stage.original, protected)?;
            if self.files.entry(target)? != stage.original {
                return Err("Source changed before replacement".into());
            }
            self.files.publish(&stage.path, target)?;
            stage.ownsPath = false;
            Ok(())
        })();
        result.map_err(|failure| withCleanup(failure, stage.cancel()))
    }

    fn replaceSource(
        &self,
        path: &str,
        original: &str,
        replacement: &str,
        protected: Option<&str>,
    ) -> Result<(), String> {
        let target = Path::new(path);
        if let Some(stage) = self.prepare(target, original, replacement, protected, None)? {
            let synchronized = self.files.synchronize(&stage.staged);
            self.publish(
                stage,
                target,
                original,
                replacement,
                protected,
                synchronized,
            )?;
        }
        Ok(())
    }
}

impl<F: FileAccessing> SourceWriting for FileWriter<'_, F> {
    fn startGroup(
        &self,
        fileCount: usize,
        protected: Option<&str>,
    ) -> Option<Box<dyn ReplacementGrouping + '_>> {
        self.start
            .and_then(|start| start(self, fileCount, protected))
    }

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

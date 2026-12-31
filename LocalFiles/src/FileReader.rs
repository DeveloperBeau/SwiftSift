use crate::{Contents, FileAccessing};
use Domain::SourceReading;
use std::path::Path;

/// A reader for regular UTF-8 files that preserves every byte.
pub struct FileReader<'a, F> {
    files: &'a F,
}

impl<'a, F: FileAccessing> FileReader<'a, F> {
    /// Creates a reader with an explicit file access boundary.
    pub fn new(files: &'a F) -> Self {
        Self { files }
    }

    fn readSource(&self, path: &str, protected: Option<&str>) -> Result<String, String> {
        let path = Path::new(path);
        let (mut file, metadata) = Contents::open(self.files, path, false, protected)?;
        let bytes = Contents::read(self.files, path, &mut file, metadata)?;
        Contents::requireDistinct(self.files, metadata, protected)?;
        String::from_utf8(bytes).map_err(|_| "Source is not UTF-8".into())
    }
}

impl<F: FileAccessing> SourceReading for FileReader<'_, F> {
    fn read(&self, path: &str) -> Result<String, String> {
        self.readSource(path, None)
    }

    fn readDistinct(&self, path: &str, protected: &str) -> Result<String, String> {
        self.readSource(path, Some(protected))
    }
}

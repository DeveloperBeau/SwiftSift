use Domain::{SourceReading, SourceWriting};

/// Source access that keeps a supplied configuration separate from every input file.
pub(super) struct ProfileSources<'a> {
    reader: &'a dyn SourceReading,
    writer: &'a dyn SourceWriting,
    configuration: Option<&'a str>,
}

impl<'a> ProfileSources<'a> {
    pub(super) fn new(
        reader: &'a dyn SourceReading,
        writer: &'a dyn SourceWriting,
        configuration: Option<&'a str>,
    ) -> Self {
        Self {
            reader,
            writer,
            configuration,
        }
    }
}

impl SourceReading for ProfileSources<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        match self.configuration {
            Some(file) => self.reader.readDistinct(path, file),
            None => self.reader.read(path),
        }
    }
}

impl SourceWriting for ProfileSources<'_> {
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        match self.configuration {
            Some(file) => self
                .writer
                .replaceDistinct(path, original, replacement, file),
            None => self.writer.replace(path, original, replacement),
        }
    }
}

use Domain::{CheckedSource, Checking, SourceReading};

/// A job that reports one source revision without writing.
pub struct CheckJob<'a> {
    reader: &'a dyn SourceReading,
    checker: &'a dyn Checking,
}

impl<'a> CheckJob<'a> {
    /// Creates a check with the reader and source analysis it needs.
    pub fn new(reader: &'a dyn SourceReading, checker: &'a dyn Checking) -> Self {
        Self { reader, checker }
    }

    /// Checks one path and returns the findings with their original source.
    pub fn run(&self, path: &str) -> Result<CheckedSource, String> {
        CheckedSource::read(path, self.reader, self.checker)
    }
}

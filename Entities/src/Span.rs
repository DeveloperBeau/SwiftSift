/// A half-open UTF-8 byte range validated against a source revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    start: usize,
    end: usize,
}

impl Span {
    /// Returns a span when both offsets are ordered character boundaries in the source.
    pub fn new(source: &str, start: usize, end: usize) -> Option<Self> {
        source.get(start..end)?;
        Some(Self { start, end })
    }

    /// The first included byte offset or the insertion point for an empty span.
    pub fn start(self) -> usize {
        self.start
    }

    /// The exclusive upper byte offset.
    pub fn end(self) -> usize {
        self.end
    }

    /// Returns the original text when the supplied source supports these offsets.
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.start..self.end)
    }
}

/// A syntax failure and the zero-based byte offset of its cause in the inspected source.
#[derive(Debug, Eq, PartialEq)]
pub struct SyntaxFailure {
    /// The explanation returned by the original string-based API.
    pub reason: String,
    /// The byte offset of the offending fragment or unmatched directive.
    pub offset: usize,
}

impl SyntaxFailure {
    /// Attaches a byte offset to a syntax error and includes it in the message.
    pub fn at(reason: &str, offset: usize) -> Self {
        Self {
            reason: format!("{reason} at byte {offset}"),
            offset,
        }
    }
}

/// The lexical role of a source fragment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenKind {
    /// An identifier or keyword.
    word,
    /// A run of whitespace including line breaks.
    whitespace,
    /// A line or block comment.
    comment,
    /// A literal value.
    literal,
    /// One slash or hash run delimiting a hash-delimited regex literal.
    patternDelimiter,
    /// A quote, raw delimiter or the opening escape of a string interpolation.
    stringDelimiter,
    /// Text and ordinary escape sequences within one string.
    stringSegment,
    /// Indentation, framing line breaks or a continuation escape in a multiline string.
    stringLayout,
    /// An operator or delimiter.
    symbol,
    /// Unclassified text retained for lossless reconstruction.
    unknown,
}

impl TokenKind {
    /// Reports whether a byte is a space, horizontal tab, carriage return or line feed.
    pub fn isPlainWhitespace(byte: u8) -> bool {
        matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
    }
}

use crate::{Span, TokenKind};

/// A lexical fragment whose spelling stays in the source buffer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token {
    /// The fragment's role.
    pub kind: TokenKind,
    /// The fragment's original byte range.
    pub span: Span,
}

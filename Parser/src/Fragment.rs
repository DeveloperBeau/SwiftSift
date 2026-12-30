use Entities::{Span, TokenKind};

pub(super) struct Fragment<'a> {
    pub(super) kind: TokenKind,
    pub(super) text: &'a str,
    pub(super) span: Span,
}

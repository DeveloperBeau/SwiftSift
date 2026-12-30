use crate::{Span, TokenKind};

/// A lexical fragment whose spelling stays in the source buffer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token {
    /// The fragment's role.
    pub kind: TokenKind,
    /// The fragment's original byte range.
    pub span: Span,
}

impl Token {
    /// Checks complete ordered coverage with nonempty tokens and only plain whitespace in gaps.
    pub fn validate(source: &str, tokens: &[Self]) -> Result<(), String> {
        let mut end = 0;
        for token in tokens {
            let text = token.span.text(source).ok_or("Invalid token range")?;
            if token.span.start() != end
                || text.is_empty()
                || token.kind == TokenKind::whitespace
                    && !text.bytes().all(TokenKind::isPlainWhitespace)
            {
                return Err("Invalid token stream".into());
            }
            end = token.span.end();
        }
        if end != source.len() {
            return Err("Incomplete token stream".into());
        }
        Ok(())
    }
}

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
    /// Whether an operator in this revision could introduce a bare regex literal.
    pub fn mayStartRegex(&self, source: &str) -> bool {
        self.kind == TokenKind::symbol
            && self.span.text(source).is_some_and(|text| {
                text.match_indices('/').any(|(offset, _)| {
                    let next = self.span.start() + offset + 1;
                    source
                        .as_bytes()
                        .get(next)
                        .is_some_and(|byte| !TokenKind::isPlainWhitespace(*byte))
                })
            })
    }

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

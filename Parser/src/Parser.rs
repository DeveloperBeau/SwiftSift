use crate::Fragments::Fragment;
use crate::Grammar::Scope;
use Entities::{Statement, Token, TokenKind};

/// A parser for unconditional imports and simple bindings.
pub struct Parser;

impl Parser {
    /// Parses all tokens from one successful scan of this source or rejects the whole revision.
    pub fn statements(&self, source: &str, tokens: &[Token]) -> Result<Vec<Statement>, String> {
        let mut scope = Scope::default();
        let mut line = Vec::with_capacity(4);
        let mut offset = 0;
        for token in tokens {
            let span = token.span;
            let text = span
                .text(source)
                .filter(|text| !text.is_empty() && span.start() == offset)
                .ok_or_else(|| format!("Invalid token range at byte {offset}"))?;
            if text.contains('\0') {
                return Err(format!("Null byte in token at byte {offset}"));
            }
            match token.kind {
                TokenKind::unknown if offset == 0 && text == "\u{feff}" => (),
                TokenKind::whitespace | TokenKind::comment
                    if isTrivia(token.kind, text, &source[..offset]) =>
                {
                    if text.contains(['\r', '\n']) {
                        scope.parse(source, &line)?;
                        line.clear();
                    }
                }
                TokenKind::word | TokenKind::literal | TokenKind::symbol
                    if line.len() < 4 && !text.contains(['\r', '\n']) =>
                {
                    line.push(Fragment {
                        kind: token.kind,
                        text,
                        span,
                    });
                }
                _ => return Err(format!("Unsupported token at byte {offset}")),
            }
            offset = span.end();
        }
        if offset != source.len() {
            return Err(format!("Incomplete token stream at byte {offset}"));
        }
        scope.parse(source, &line)?;
        scope.finish()
    }
}

fn isTrivia(kind: TokenKind, text: &str, prefix: &str) -> bool {
    if kind == TokenKind::whitespace {
        return text
            .bytes()
            .all(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
    }
    (text.starts_with("//") || text.starts_with("#!") && prefix.is_empty())
        && !text.contains(['\r', '\n'])
        || text.len() >= 4 && text.starts_with("/*") && text.ends_with("*/")
}

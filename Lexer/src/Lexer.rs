use crate::NumberContext::NumberContext;
use crate::{Characters, Spellings, Strings};
use Entities::{Span, SyntaxFailure, Token, TokenKind};

/// A lossless scanner for Swift source.
pub struct Lexer;

impl Lexer {
    /// Returns contiguous source ranges or a diagnostic at the start of an ambiguous token.
    pub fn tokens(&self, source: &str) -> Result<Vec<Token>, String> {
        self.scan(source).map_err(|failure| failure.reason)
    }

    /// Scans the entire source and keeps the byte position of a failure.
    pub fn scan(&self, source: &str) -> Result<Vec<Token>, SyntaxFailure> {
        let mut tokens = Vec::new();
        let mut offset = 0;
        let mut isAttached = false;
        let mut numbers = NumberContext::expression;
        while offset < source.len() {
            let isFirst = offset == 0 || offset == 3 && source.starts_with('\u{feff}');
            let (kind, width) = fragment(
                &source[offset..],
                isAttached,
                isFirst,
                numbers.allowsFraction(),
            )
            .map_err(|reason| SyntaxFailure::at(reason, offset))?;
            let end = offset + width;
            let span = Span::new(source, offset, end).ok_or_else(|| SyntaxFailure {
                reason: "Invalid token boundary".into(),
                offset,
            })?;
            tokens.push(Token { kind, span });
            let spelling = &source[offset..end];
            if !matches!(kind, TokenKind::whitespace | TokenKind::comment) {
                numbers = numbers.after(spelling);
            }
            isAttached = match kind {
                TokenKind::comment => false,
                // Swift checks the last byte, even inside a run of whitespace.
                TokenKind::whitespace => spelling.ends_with(['\u{b}', '\u{c}']),
                _ => !matches!(spelling, "(" | "[" | "{" | "," | ";" | ":" | "\u{a0}"),
            };
            offset = end;
        }
        Ok(tokens)
    }
}

fn run(text: &str, accepts: fn(char) -> bool) -> usize {
    text.find(|value| !accepts(value)).unwrap_or(text.len())
}

fn fragment(
    text: &str,
    isAttached: bool,
    isFirst: bool,
    allowsFraction: bool,
) -> Result<(TokenKind, usize), &'static str> {
    use Entities::TokenKind::*;
    let first = text.chars().next().unwrap();
    if first == '`' {
        return Err("Unsupported backtick identifier");
    }
    if text.starts_with("#!") && !isFirst {
        return Err("Misplaced script header");
    }
    if text.starts_with("//") || text.starts_with("#!") {
        return Ok((comment, text.find(['\r', '\n']).unwrap_or(text.len())));
    }
    if text.starts_with("/*") {
        return Ok((comment, commentWidth(text)?));
    }
    if isStrayTerminator(text) {
        return Err("Unexpected comment terminator");
    }
    if first == '"' || first == '#' {
        let hashes = text.bytes().take_while(|byte| *byte == b'#').count();
        if text[hashes..].starts_with('"') {
            return Ok((literal, Strings::width(text, hashes)?));
        }
        if text[hashes..].starts_with('/') {
            return Err("Unsupported regex delimiter");
        }
        if hashes == 1 && text[1..].starts_with(Characters::isHead) {
            return Ok((symbol, Spellings::poundWidth(text)));
        }
        return Ok((unknown, hashes));
    }
    if first == '\u{feff}' {
        return Ok((unknown, first.len_utf8()));
    }
    if Characters::isSpace(first) {
        return Ok((whitespace, run(text, Characters::isSpace)));
    }
    if Characters::isHead(first)
        || first == '$' && text[1..].starts_with(Characters::isContinuation)
    {
        return Ok((word, run(text, Characters::isContinuation)));
    }
    if first.is_ascii_digit() {
        return Ok((literal, Spellings::numberWidth(text, allowsFraction)));
    }
    // Swift reserves attached question and exclamation marks for postfix use.
    if isAttached && matches!(first, '!' | '?') {
        return Ok((symbol, 1));
    }
    if first == '.' || Characters::isOperator(first) {
        let mut width = first.len_utf8();
        for (offset, value) in text.char_indices().skip(1) {
            let tail = &text[offset..];
            if tail.starts_with("//")
                || tail.starts_with("/*")
                || isStrayTerminator(tail)
                || !(Characters::extendsOperator(value) || first == '.' && value == '.')
            {
                break;
            }
            width += value.len_utf8();
        }
        return Ok((symbol, width));
    }
    if "(){}[],:;@".contains(first) {
        return Ok((symbol, 1));
    }
    Ok((unknown, first.len_utf8()))
}

// In an operator followed by a comment the slash belongs to the comment.
fn isStrayTerminator(text: &str) -> bool {
    text.starts_with("*/") && !text.starts_with("*//") && !text.starts_with("*/*")
}

// Only ASCII bytes can open or close a comment, so no stack or recursive scan is needed.
fn commentWidth(text: &str) -> Result<usize, &'static str> {
    let bytes = text.as_bytes();
    let mut cursor = 2;
    let mut depth = 1usize;
    while cursor + 1 < bytes.len() {
        match &bytes[cursor..cursor + 2] {
            b"/*" => depth += 1,
            b"*/" => {
                depth -= 1;
                if depth == 0 {
                    return Ok(cursor + 2);
                }
            }
            _ => {
                cursor += 1;
                continue;
            }
        }
        cursor += 2;
    }
    Err("Unterminated block comment")
}

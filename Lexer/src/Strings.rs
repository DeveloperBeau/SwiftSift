use crate::Scanner::Scanner;
use Entities::TokenKind::{literal, stringDelimiter, stringLayout, stringSegment, symbol};
use Entities::{Span, SyntaxFailure, Token};

impl Scanner<'_> {
    pub(super) fn quoted(&mut self, hashes: usize, depth: usize) -> Result<(), SyntaxFailure> {
        let start = self.offset;
        let error = |reason| SyntaxFailure::at(reason, start);
        let source = self.source;
        let delimiter = &source[start..start + hashes];
        let text = &source[start + hashes..];
        // A raw single-line string can start with any number of literal quotes.
        let multiline =
            text.starts_with("\"\"\"") && (hashes == 0 || text[3..].starts_with(['\r', '\n']));
        let quotes = if multiline { "\"\"\"" } else { "\"" };
        let body = start + hashes + quotes.len();
        let mut cursor = body;
        let mut lines = Vec::new();
        if self.forRules {
            self.take(stringDelimiter, start + hashes);
            self.take(stringDelimiter, body);
            if multiline && !source[body..].starts_with(['\r', '\n']) {
                return Err(error("Invalid multiline opening"));
            }
        }

        let closing = |rest: &str| {
            rest.strip_prefix(quotes)
                .is_some_and(|tail| tail.starts_with(delimiter))
        };
        while cursor < source.len() {
            let rest = &source[cursor..];
            if closing(rest) {
                if self.forRules && multiline {
                    return Err(error("Invalid multiline closing"));
                }
                break;
            }
            let escape = rest
                .strip_prefix('\\')
                .and_then(|tail| tail.strip_prefix(delimiter));
            let line = escape
                .map(|tail| tail.trim_start_matches([' ', '\t']))
                .unwrap_or(rest);
            if self.forRules && multiline && line.starts_with(['\r', '\n']) {
                let next = source.len() - line.len() + if line.starts_with("\r\n") { 2 } else { 1 };
                let following = &source[next..];
                let trimmed = following.trim_start_matches([' ', '\t']);
                let indentation = &following[..following.len() - trimmed.len()];
                if closing(trimmed) {
                    // Swift accepts a final escaped break only with raw delimiters.
                    if hashes == 0 && escape.is_some() {
                        return Err(error("Continuation before closing delimiter"));
                    }
                    self.take(stringSegment, cursor);
                    cursor = next + indentation.len();
                    self.take(stringLayout, cursor);
                    self.indent(&lines, indentation)?;
                    break;
                }
                if escape.is_some() || cursor == body {
                    self.take(stringSegment, cursor);
                    self.take(stringLayout, next);
                } else {
                    self.take(stringSegment, next);
                }
                // An empty line needs no prefix. Other lines borrow a place for it
                // until the closing indentation is known.
                if !following.starts_with(['\r', '\n']) {
                    lines.push(self.output.len());
                    self.output.push(Token {
                        kind: stringLayout,
                        span: Span::new(source, next, next).expect("line boundary"),
                    });
                }
                cursor = next;
                continue;
            }
            if let Some(tail) = escape {
                if self.forRules && tail.starts_with('(') {
                    if depth >= 32 {
                        return Err(error("Interpolation nesting limit"));
                    }
                    self.take(stringSegment, cursor);
                    self.take(stringDelimiter, cursor + 1);
                    self.take(stringDelimiter, cursor + 1 + hashes);
                    self.take(symbol, cursor + 2 + hashes);
                    self.code(depth + 1, !multiline)?;
                    cursor = self.offset;
                    continue;
                }
                let (width, lineBreak) = escapeWidth(tail).map_err(error)?;
                cursor += 1 + hashes + width;
                if lineBreak && self.forRules {
                    self.take(stringSegment, cursor);
                }
            } else if !multiline && rest.starts_with(['\r', '\n']) {
                return Err(error("Line break in string"));
            } else {
                let scalar = rest.chars().next().expect("nonempty source");
                if self.forRules && scalar.is_ascii_control() && !(multiline && scalar == '\t') {
                    return Err(SyntaxFailure::at(
                        "Invalid string control character",
                        cursor,
                    ));
                }
                cursor += scalar.len_utf8();
            }
        }
        if cursor == source.len() {
            return Err(error("Unterminated string"));
        }
        let end = cursor + quotes.len() + hashes;
        if hashes > 0 && source[end..].starts_with('#') {
            return Err(error("Excess closing hashes"));
        }
        if self.forRules {
            self.take(stringSegment, cursor);
            self.take(stringDelimiter, cursor + quotes.len());
            self.take(stringDelimiter, end);
        } else {
            self.take(literal, end);
        }
        Ok(())
    }

    fn indent(&mut self, lines: &[usize], prefix: &str) -> Result<(), SyntaxFailure> {
        if !lines.is_empty() {
            self.needsCompaction = true;
        }
        if prefix.is_empty() {
            return Ok(());
        }
        for &index in lines {
            let start = self.output[index].span.start();
            if !self.source[start..].starts_with(prefix) {
                return Err(SyntaxFailure::at("Invalid multiline indentation", start));
            }
            let end = start + prefix.len();
            self.output[index].span = Span::new(self.source, start, end).expect("line indentation");
            let first = &mut self.output[index + 1];
            first.span = Span::new(self.source, end, first.span.end()).expect("line content");
        }
        Ok(())
    }
}

// A decoded newline ends a Swift string segment even when its spelling has no line break.
fn escapeWidth(text: &str) -> Result<(usize, bool), &'static str> {
    match text.as_bytes().first() {
        Some(b'0' | b'\\' | b't' | b'"' | b'\'') => Ok((1, false)),
        Some(b'n' | b'r') => Ok((1, true)),
        Some(b'(') => Err("Unsupported interpolation"),
        Some(b'u') if text.starts_with("u{") => {
            let digits = text[2..].bytes().take_while(u8::is_ascii_hexdigit).count();
            if !(1..=8).contains(&digits) || text.as_bytes().get(2 + digits) != Some(&b'}') {
                return Err("Invalid Unicode escape");
            }
            let scalar = u32::from_str_radix(&text[2..2 + digits], 16)
                .ok()
                .and_then(char::from_u32)
                .ok_or("Invalid Unicode escape")?;
            Ok((digits + 3, matches!(scalar, '\r' | '\n')))
        }
        Some(b'\r' | b'\n' | b' ' | b'\t') => Err("Unsupported line continuation"),
        _ => Err("Invalid string escape"),
    }
}

use crate::Scanner::Scanner;
use Entities::SyntaxFailure;
use Entities::TokenKind::{literal, patternDelimiter};

impl Scanner<'_> {
    // A hash-delimited pattern can contain slashes, quotes and comment openers.
    pub(super) fn extendedPattern(
        &mut self,
        hashes: usize,
        singleLine: bool,
    ) -> Result<(), SyntaxFailure> {
        let start = self.offset;
        let source = self.source;
        let bytes = source.as_bytes();
        let body = start + hashes + 1;
        let first = source[body..].trim_start_matches([' ', '\t']);
        let multiline = first.starts_with(['\r', '\n']);
        let problem = |message| SyntaxFailure::at(message, start);
        let mut onlyIndent = false;
        let mut escaped = false;
        let mut cursor = source.len() - first.len();
        while cursor < bytes.len() {
            let byte = bytes[cursor];
            if matches!(byte, b'\r' | b'\n') {
                if !multiline {
                    return Err(problem("Unterminated regex literal"));
                }
                if singleLine {
                    return Err(SyntaxFailure::at("Line break in interpolation", cursor));
                }
                onlyIndent = true;
                escaped = false;
            } else if !escaped
                && byte == b'/'
                && source[cursor + 1..].starts_with(&source[start..start + hashes])
            {
                let end = cursor + 1 + hashes;
                if bytes.get(end) == Some(&b'#') {
                    return Err(problem("Excess regex closing hashes"));
                }
                if multiline && !onlyIndent {
                    return Err(problem("Misplaced multiline regex delimiter"));
                }
                self.take(patternDelimiter, start + hashes);
                self.take(patternDelimiter, body);
                self.take(literal, cursor);
                self.take(patternDelimiter, cursor + 1);
                self.take(patternDelimiter, end);
                return Ok(());
            } else {
                onlyIndent &= matches!(byte, b' ' | b'\t');
                if byte.is_ascii_control() && !(multiline && byte == b'\t') {
                    return Err(SyntaxFailure::at(
                        "Control character in regex literal",
                        cursor,
                    ));
                }
                escaped = !escaped && byte == b'\\';
            }
            cursor += 1;
        }
        Err(problem("Unterminated regex literal"))
    }
}

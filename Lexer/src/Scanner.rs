use crate::BareSlash::BareSlash;
use crate::NumberContext::NumberContext;
use crate::PatternContext::PatternContext;
use crate::{Characters, Spellings};
use Entities::{Span, SyntaxFailure, Token, TokenKind};

/// A cursor over one source, including the Swift expressions within its strings.
pub(super) struct Scanner<'a> {
    pub(super) source: &'a str,
    pub(super) offset: usize,
    pub(super) forRules: bool,
    pub(super) output: Vec<Token>,
    pub(super) needsCompaction: bool,
}

impl<'a> Scanner<'a> {
    pub(super) fn new(source: &'a str, forRules: bool) -> Self {
        Self {
            source,
            offset: 0,
            forRules,
            output: Vec::new(),
            needsCompaction: false,
        }
    }

    pub(super) fn tokens(mut self) -> Result<Vec<Token>, SyntaxFailure> {
        self.code(0, false)?;
        if self.needsCompaction {
            self.output
                .retain(|token| token.span.start() != token.span.end());
        }
        Ok(self.output)
    }

    pub(super) fn take(&mut self, kind: TokenKind, end: usize) {
        if self.offset != end {
            let span = Span::new(self.source, self.offset, end).expect("scanner boundaries");
            self.output.push(Token { kind, span });
            self.offset = end;
        }
    }

    // Only string interpolation nests this call. Ordinary parentheses use a bounded stack.
    pub(super) fn code(&mut self, depth: usize, singleLine: bool) -> Result<(), SyntaxFailure> {
        let origin = self.offset;
        let mut closing = Vec::new();
        let mut numbers = NumberContext::expression;
        let mut isAttached = false;
        let mut context = if depth == 0 {
            PatternContext::value
        } else {
            PatternContext::argument
        };
        while self.offset < self.source.len() {
            let start = self.offset;
            let text = &self.source[start..];
            let hashes = text.bytes().take_while(|byte| *byte == b'#').count();
            let opening = &text[hashes..];
            let startsPattern = self.forRules && hashes > 0 && opening.starts_with('/');
            if startsPattern || opening.starts_with('"') {
                if startsPattern {
                    self.extendedPattern(hashes, singleLine)?;
                } else {
                    self.quoted(hashes, depth)?;
                }
                numbers = numbers.after(&self.source[start..self.offset]);
                isAttached = true;
                context = PatternContext::operand;
                continue;
            }
            let isFirst = start == 0 || start == 3 && self.source.starts_with('\u{feff}');
            let (kind, width) = fragment(
                text,
                isAttached,
                isFirst,
                numbers.allowsFraction(),
                hashes,
                self.forRules,
            )
            .map_err(|reason| SyntaxFailure::at(reason, start))?;
            let spelling = &text[..width];
            let mut isAmbiguous = false;
            if self.forRules
                && !isAttached
                && kind == TokenKind::symbol
                && let Some(slash) = spelling.find('/')
            {
                match BareSlash::classify(text, width, slash, context) {
                    BareSlash::pattern(end) => {
                        self.take(TokenKind::symbol, start + slash);
                        self.take(TokenKind::symbol, start + slash + 1);
                        self.take(TokenKind::literal, start + end);
                        self.take(TokenKind::symbol, start + end + 1);
                        numbers = numbers.after(&self.source[start..self.offset]);
                        isAttached = true;
                        context = PatternContext::operand;
                        continue;
                    }
                    BareSlash::operation => (),
                    BareSlash::ambiguous => isAmbiguous = true,
                }
            }
            if singleLine
                && kind == TokenKind::whitespace
                && let Some(index) = spelling.find(['\r', '\n'])
            {
                return Err(SyntaxFailure::at(
                    "Line break in interpolation",
                    start + index,
                ));
            }
            self.take(kind, start + width);
            if depth != 0 && kind == TokenKind::symbol {
                match spelling {
                    ")" if closing.is_empty() => return Ok(()),
                    ")" | "]" | "}" => {
                        if closing.pop() != Some(spelling) {
                            return Err(SyntaxFailure::at(
                                "Mismatched interpolation delimiter",
                                start,
                            ));
                        }
                    }
                    "(" | "[" | "{" => {
                        if closing.len() >= 1024 {
                            return Err(SyntaxFailure::at("Interpolation delimiter limit", start));
                        }
                        closing.push(match spelling {
                            "(" => ")",
                            "[" => "]",
                            _ => "}",
                        });
                    }
                    // Swift can pass an operator as an argument, including at the interpolation root.
                    _ if isAmbiguous
                        && !(matches!(context, PatternContext::argument)
                            && matches!(closing.last(), None | Some(&")"))
                            && endsArgument(&text[width..]))
                        && self
                            .output
                            .last()
                            .is_some_and(|token| token.mayStartRegex(self.source)) =>
                    {
                        return Err(SyntaxFailure::at("Ambiguous interpolation slash", start));
                    }
                    _ => (),
                }
            }
            if !matches!(kind, TokenKind::whitespace | TokenKind::comment) {
                numbers = numbers.after(spelling);
                context = context.after(kind, spelling, isAttached);
            }
            isAttached = match kind {
                TokenKind::comment => false,
                // Swift checks the last byte, even inside a run of whitespace.
                TokenKind::whitespace => spelling.ends_with(['\u{b}', '\u{c}']),
                _ => !matches!(spelling, "(" | "[" | "{" | "," | ";" | ":" | "\u{a0}"),
            };
        }
        if depth != 0 {
            return Err(SyntaxFailure::at("Unterminated interpolation", origin - 1));
        }
        Ok(())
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
    hashes: usize,
    forRules: bool,
) -> Result<(TokenKind, usize), &'static str> {
    use Entities::TokenKind::*;
    let first = text.chars().next().unwrap();
    if first == '`' {
        if !forRules {
            return Err("Unsupported backtick identifier");
        }
        return Ok((word, Spellings::quotedNameWidth(text)?));
    }
    if text.starts_with("#!") && !isFirst {
        return Err("Misplaced script header");
    }
    if text.starts_with("#!") {
        return Ok((comment, lineWidth(text)));
    }
    if let Some(width) = leadingComment(text) {
        return Ok((comment, width?));
    }
    if isStrayTerminator(text) {
        return Err("Unexpected comment terminator");
    }
    if hashes > 0 {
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
    // Swift recovers a detached combining mark and the following name as
    // one identifier. A keyword inside that identifier has no separate role.
    if Characters::isHead(first)
        || forRules && Characters::isCombining(first)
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

// Look past trivia without consuming the tokens needed for line and directive checks.
fn endsArgument(mut text: &str) -> bool {
    loop {
        text = text.trim_start_matches(Characters::isSpace);
        match leadingComment(text) {
            Some(Ok(width)) => text = &text[width..],
            Some(Err(_)) => return false,
            None => return text.starts_with([',', ')']),
        }
    }
}

fn leadingComment(text: &str) -> Option<Result<usize, &'static str>> {
    if text.starts_with("//") {
        Some(Ok(lineWidth(text)))
    } else if text.starts_with("/*") {
        Some(commentWidth(text))
    } else {
        None
    }
}

fn lineWidth(text: &str) -> usize {
    text.find(['\r', '\n']).unwrap_or(text.len())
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

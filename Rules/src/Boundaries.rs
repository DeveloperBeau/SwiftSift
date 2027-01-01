use crate::Rules;
use Entities::{Analysis, BoundaryRule, Edit, Finding, Span, Token, TokenKind};

fn message(rule: BoundaryRule) -> &'static str {
    match rule {
        BoundaryRule::leadingWhitespace => "Files should not contain leading whitespace",
        BoundaryRule::trailingNewline => "Files should have a single trailing newline",
        BoundaryRule::linebreakAtEndOfFile => "Add empty blank line at end of file.",
        BoundaryRule::linebreaks => {
            "Use specified linebreak character for all linebreaks (CR, LF or CRLF)."
        }
    }
}

impl Rules {
    /// Checks one boundary policy on a complete scan without requiring declaration syntax.
    pub fn boundaryAnalysis(
        &self,
        source: &str,
        tokens: &[Token],
        rule: BoundaryRule,
    ) -> Result<Analysis, String> {
        Token::validate(source, tokens)?;
        let marker = if rule.title().is_some() {
            "swiftlint:"
        } else {
            "swiftformat:"
        };
        if let Some(lastMarker) = source.rfind(marker) {
            for token in tokens
                .iter()
                .take_while(|token| token.span.start() <= lastMarker)
            {
                let text = token.span.text(source).expect("validated token");
                if token.kind == TokenKind::comment && text.contains(marker) {
                    return Err("Unsupported rule directive in a comment".into());
                }
                // An opening slash can hide a real comment inside an apparent quoted string.
                if token.kind == TokenKind::symbol
                    && text.match_indices('/').any(|(offset, _)| {
                        let next = token.span.start() + offset + 1;
                        source
                            .as_bytes()
                            .get(next)
                            .is_some_and(|byte| !TokenKind::isPlainWhitespace(*byte))
                    })
                {
                    return Err("Ambiguous rule directive after a slash".into());
                }
            }
        }
        let mut result = Analysis {
            findings: Vec::new(),
            edits: Vec::new(),
        };
        let content = source.strip_prefix('\u{feff}').unwrap_or(source);
        let start = source.len() - content.len();
        if content.starts_with('\u{feff}') || content.contains(['\0', '\u{b}', '\u{c}']) {
            return Err("Unsupported source control character".into());
        }
        if content.is_empty() {
            return Ok(result);
        }
        let mut offer = |at, from, to, text: &str| -> Result<(), String> {
            // Bound the live findings even for a file made entirely of carriage returns.
            if result.edits.len() >= 65_536 {
                return Err("Too many file boundary changes".into());
            }
            let span = Span::new(source, from, to).ok_or("Invalid whitespace range")?;
            let point = Span::new(source, at, at).ok_or("Invalid diagnostic offset")?;
            result.findings.push(Finding {
                ruleID: rule.identifier().into(),
                span: point,
                message: message(rule).into(),
            });
            result.edits.push(Edit {
                ruleID: rule.identifier().into(),
                span,
                replacement: text.into(),
            });
            Ok(())
        };
        match rule {
            BoundaryRule::leadingWhitespace => {
                let width = content
                    .bytes()
                    .take_while(|byte| TokenKind::isPlainWhitespace(*byte))
                    .count();
                let remaining = &content[width..];
                if remaining.starts_with(char::is_whitespace) || remaining.starts_with('\u{feff}') {
                    return Err("Unsupported leading whitespace".into());
                }
                if remaining.len() != content.len() && content != "\n" {
                    offer(start, start, source.len() - remaining.len(), "")?;
                }
            }
            BoundaryRule::trailingNewline => {
                let body = content.trim_end_matches(['\r', '\n']);
                let tail = &content[body.len()..];
                if tail.is_empty() {
                    offer(source.len(), source.len(), source.len(), "\n")?;
                } else {
                    let first = ending(tail);
                    if first.len() < tail.len() {
                        let last = if tail.ends_with("\r\n") { 2 } else { 1 };
                        offer(
                            source.len() - last,
                            start + body.len() + first.len(),
                            source.len(),
                            "",
                        )?;
                    }
                }
            }
            BoundaryRule::linebreakAtEndOfFile => {
                let meaningful = content.trim_end_matches([' ', '\t', '\u{a0}']);
                if !meaningful.is_empty() && !meaningful.ends_with(['\r', '\n']) {
                    offer(
                        source.len(),
                        source.len(),
                        source.len(),
                        preferredEnding(content),
                    )?;
                }
            }
            BoundaryRule::linebreaks => {
                for (offset, _) in source.match_indices('\r') {
                    let width = ending(&source[offset..]).len();
                    offer(offset, offset, offset + width, "\n")?;
                }
            }
        }
        Ok(result)
    }
}

fn ending(text: &str) -> &'static str {
    if text.starts_with("\r\n") {
        "\r\n"
    } else if text.starts_with('\r') {
        "\r"
    } else {
        "\n"
    }
}

fn preferredEnding(mut text: &str) -> &'static str {
    let (mut lf, mut cr, mut pairs) = (0usize, 0usize, 0usize);
    while let Some(index) = text.find(['\r', '\n']) {
        let linebreak = ending(&text[index..]);
        match linebreak {
            "\r\n" => pairs += 1,
            "\r" => cr += 1,
            _ => lf += 1,
        }
        text = &text[index + linebreak.len()..];
    }
    if lf >= cr && lf >= pairs {
        "\n"
    } else if cr >= pairs {
        "\r"
    } else {
        "\r\n"
    }
}

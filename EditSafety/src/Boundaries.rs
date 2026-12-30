use crate::Inspecting;
use Entities::{BoundaryRule, Edit, Inspection, Revision, Token, TokenKind};

pub(super) fn revision(
    inspector: &dyn Inspecting,
    source: &str,
    rule: BoundaryRule,
) -> Result<Revision, String> {
    let original = inspector.inspect(source)?;
    validate(source, &original)?;
    let analysis = &original.analysis;
    if analysis.edits.len() != analysis.findings.len()
        || rule != BoundaryRule::linebreaks && analysis.edits.len() > 1
    {
        return Err("Inconsistent boundary reports".into());
    }
    if analysis.edits.is_empty() {
        return Ok(Revision {
            source: source.into(),
            findings: Vec::new(),
        });
    }

    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for (edit, finding) in analysis.edits.iter().zip(&analysis.findings) {
        if edit.span.start() < cursor
            || edit.ruleID != rule.identifier()
            || finding.ruleID != rule.identifier()
            || finding.span.text(source) != Some("")
            || !permits(source, rule, edit, finding.span.start())
        {
            return Err("Unauthorized file boundary edit".into());
        }
        output.push_str(&source[cursor..edit.span.start()]);
        output.push_str(&edit.replacement);
        cursor = edit.span.end();
    }
    output.push_str(&source[cursor..]);

    if rule == BoundaryRule::linebreaks && output.contains('\r') {
        return Err("Incomplete line ending correction".into());
    }
    let updated = inspector.inspect(&output)?;
    validate(&output, &updated)?;
    if !updated.analysis.edits.is_empty() || !updated.analysis.findings.is_empty() {
        return Err("Unstable boundary correction".into());
    }
    if !preservesTokens(source, &original.tokens, &output, &updated.tokens, rule) {
        return Err("Changed significant tokens".into());
    }
    Ok(Revision {
        source: output,
        findings: Vec::new(),
    })
}

fn validate(source: &str, snapshot: &Inspection) -> Result<(), String> {
    Token::validate(source, &snapshot.tokens)?;
    if !snapshot.statements.is_empty() {
        return Err("Unexpected declarations in a boundary inspection".into());
    }
    Ok(())
}

// Check the shape of a safe change independently of the style that requested it.
fn permits(source: &str, rule: BoundaryRule, edit: &Edit, point: usize) -> bool {
    let Some(selected) = edit.span.text(source) else {
        return false;
    };
    let before = &source[..edit.span.start()];
    let after = &source[edit.span.end()..];
    let replacement = edit.replacement.as_str();
    match rule {
        BoundaryRule::leadingWhitespace => {
            point == before.len()
                && matches!(before, "" | "\u{feff}")
                && !selected.is_empty()
                && selected.bytes().all(TokenKind::isPlainWhitespace)
                && after
                    .bytes()
                    .next()
                    .is_none_or(|byte| !TokenKind::isPlainWhitespace(byte))
                && replacement.is_empty()
        }
        BoundaryRule::trailingNewline if !selected.is_empty() => {
            let tail = before.trim_end_matches(['\r', '\n']);
            let last = if selected.ends_with("\r\n") { 2 } else { 1 };
            after.is_empty()
                && matches!(&before[tail.len()..], "\r" | "\n" | "\r\n")
                && !(before.ends_with('\r') && selected.starts_with('\n'))
                && selected.bytes().all(|byte| matches!(byte, b'\r' | b'\n'))
                && point == source.len() - last
                && replacement.is_empty()
        }
        BoundaryRule::trailingNewline | BoundaryRule::linebreakAtEndOfFile => {
            !matches!(source, "" | "\u{feff}")
                && !source.ends_with(['\r', '\n'])
                && point == source.len()
                && before.len() == source.len()
                && (replacement == "\n"
                    || rule == BoundaryRule::linebreakAtEndOfFile
                        && matches!(replacement, "\r" | "\r\n"))
        }
        BoundaryRule::linebreaks => {
            point == before.len()
                && (selected == "\r\n" || selected == "\r" && !after.starts_with('\n'))
                && replacement == "\n"
        }
    }
}

fn preservesTokens(
    source: &str,
    original: &[Token],
    output: &str,
    updated: &[Token],
    rule: BoundaryRule,
) -> bool {
    fn significant(tokens: &[Token]) -> impl Iterator<Item = &Token> {
        tokens
            .iter()
            .filter(|token| token.kind != TokenKind::whitespace)
    }
    let mut revised = significant(updated);
    for token in significant(original) {
        let Some(next) = revised.next() else {
            return false;
        };
        if next.kind != token.kind {
            return false;
        }
        let before = token.span.text(source).expect("validated token");
        let after = next.span.text(output).expect("validated token");
        if before != after
            && !(rule == BoundaryRule::linebreaks
                && matches!(
                    token.kind,
                    TokenKind::comment
                        | TokenKind::literal
                        | TokenKind::stringSegment
                        | TokenKind::stringLayout
                )
                && normalized(before).eq(after.bytes()))
        {
            return false;
        }
    }
    revised.next().is_none()
}

fn normalized(text: &str) -> impl Iterator<Item = u8> + '_ {
    let mut bytes = text.bytes().peekable();
    std::iter::from_fn(move || {
        let byte = bytes.next()?;
        if byte == b'\r' {
            bytes.next_if_eq(&b'\n');
            Some(b'\n')
        } else {
            Some(byte)
        }
    })
}

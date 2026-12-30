use Entities::{AssignmentSeparator, Inspection, Statement, TokenKind};

pub(super) fn validate(source: &str, inspection: &Inspection) -> Result<(), String> {
    let mut end = 0;
    for token in &inspection.tokens {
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
    let mut end = 0;
    for finding in &inspection.analysis.findings {
        if finding.span.start() < end || finding.span.text(source).is_none_or(str::is_empty) {
            return Err("Invalid finding range".into());
        }
        end = finding.span.end();
    }
    let mut last = 0;
    for &statement in &inspection.statements {
        let span = match statement {
            Statement::boundary => continue,
            Statement::plainImport { module } => module,
            Statement::binding { separator } => {
                let span = separator.span();
                AssignmentSeparator::new(source, span).ok_or("Invalid assignment separator")?;
                let before = source.as_bytes()[..span.start()].last();
                let after = source.as_bytes().get(span.end());
                if [before, after]
                    .into_iter()
                    .any(|byte| byte.copied().is_none_or(TokenKind::isPlainWhitespace))
                {
                    return Err("Incomplete assignment separator".into());
                }
                span
            }
        };
        if span.start() < last || span.text(source).is_none_or(str::is_empty) {
            return Err("Invalid declaration range".into());
        }
        last = span.end();
    }
    verifyCoverage(source, inspection)?;
    verifyImportRanges(inspection)
}

pub(super) fn applying(source: &str, inspection: &Inspection) -> Result<String, String> {
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    let mut signs = inspection
        .tokens
        .iter()
        .filter(|token| token.kind == TokenKind::symbol && token.span.text(source) == Some("="))
        .peekable();
    for edit in &inspection.analysis.edits {
        if edit.ruleID != AssignmentSeparator::RuleID
            || edit.replacement != AssignmentSeparator::Canonical
        {
            return Err("Unauthorized assignment edit".into());
        }
        while signs
            .peek()
            .is_some_and(|token| token.span.start() < edit.span.start())
        {
            signs.next();
        }
        if signs
            .next()
            .is_none_or(|token| token.span.end() > edit.span.end())
        {
            return Err("Missing assignment token".into());
        }
        output.push_str(&source[cursor..edit.span.start()]);
        output.push_str(&edit.replacement);
        cursor = edit.span.end();
    }
    output.push_str(&source[cursor..]);
    Ok(output)
}

pub(super) fn preservesSyntax(
    source: &str,
    original: &Inspection,
    output: &str,
    updated: &Inspection,
) -> bool {
    fn significant<'a>(
        source: &'a str,
        inspection: &'a Inspection,
    ) -> impl Iterator<Item = (TokenKind, &'a str)> {
        inspection
            .tokens
            .iter()
            .filter(|token| token.kind != TokenKind::whitespace)
            .map(|token| {
                (
                    token.kind,
                    token.span.text(source).expect("validated token"),
                )
            })
    }
    if !significant(source, original).eq(significant(output, updated))
        || original.statements.len() != updated.statements.len()
    {
        return false;
    }
    let mut beforeEnd = 0;
    let mut afterEnd = 0;
    for (before, after) in original.statements.iter().zip(&updated.statements) {
        let (left, right) = match (before, after) {
            (Statement::boundary, Statement::boundary) => continue,
            (Statement::binding { separator: left }, Statement::binding { separator: right }) => {
                (left.span(), right.span())
            }
            (Statement::plainImport { module: left }, Statement::plainImport { module: right })
                if left.text(source) == right.text(output) =>
            {
                (*left, *right)
            }
            _ => return false,
        };
        if source[beforeEnd..left.start()] != output[afterEnd..right.start()] {
            return false;
        }
        beforeEnd = left.end();
        afterEnd = right.end();
    }
    source[beforeEnd..] == output[afterEnd..]
}

fn importReports(inspection: &Inspection) -> impl Iterator<Item = (Option<usize>, &str, &str)> {
    let mut declarations = inspection.statements.iter().enumerate();
    inspection
        .analysis
        .findings
        .iter()
        .filter(|finding| finding.ruleID != AssignmentSeparator::RuleID)
        .map(move |finding| {
            let position = declarations.find_map(|(index, statement)| match statement {
                Statement::plainImport { module } if *module == finding.span => Some(index),
                _ => None,
            });
            (position, finding.ruleID.as_str(), finding.message.as_str())
        })
}

fn verifyImportRanges(inspection: &Inspection) -> Result<(), String> {
    if importReports(inspection).any(|(position, _, _)| position.is_none()) {
        return Err("Invalid import finding".into());
    }
    Ok(())
}

pub(super) fn preservesFindings(original: &Inspection, updated: &Inspection) -> bool {
    importReports(original).eq(importReports(updated))
}

fn verifyCoverage(source: &str, inspection: &Inspection) -> Result<(), String> {
    let mut cursor = 0;
    for edit in &inspection.analysis.edits {
        if edit.span.start() < cursor || edit.span.start() == edit.span.end() {
            return Err("Overlapping or unordered edits".into());
        }
        cursor = edit.span.end();
    }
    let expected = inspection
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::binding { separator } if !separator.isCanonical(source) => {
                Some(separator.span())
            }
            _ => None,
        });
    let reported = inspection
        .analysis
        .findings
        .iter()
        .filter(|issue| issue.ruleID == AssignmentSeparator::RuleID)
        .map(|issue| issue.span);
    if !expected.clone().eq(reported) {
        return Err("Inconsistent assignment findings".into());
    }
    if !expected.eq(inspection.analysis.edits.iter().map(|edit| edit.span)) {
        return Err("Inconsistent assignment edits".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{preservesSyntax, validate};
    use Entities::{Analysis, Inspection, Span, Statement, Token, TokenKind::*};

    #[test]
    fn matchingDeclarationsCannotHideChangedTrailingWhitespace() {
        let source = "import A \n";
        let output = "import A\t\n";
        let inspection = |text: &str| Inspection {
            tokens: [
                (word, 0, 6),
                (whitespace, 6, 7),
                (word, 7, 8),
                (whitespace, 8, 10),
            ]
            .into_iter()
            .map(|(kind, start, end)| Token {
                kind,
                span: Span::new(text, start, end).unwrap(),
            })
            .collect(),
            statements: vec![Statement::plainImport {
                module: Span::new(text, 7, 8).unwrap(),
            }],
            analysis: Analysis {
                findings: vec![],
                edits: vec![],
            },
        };
        let before = inspection(source);
        let after = inspection(output);
        validate(source, &before).unwrap();
        validate(output, &after).unwrap();
        assert!(preservesSyntax(source, &before, source, &before));
        assert!(!preservesSyntax(source, &before, output, &after));
    }

    #[test]
    fn matchingGapsCannotHideReassignedImportRanges() {
        let source = "import A\nimport A\nimport A";
        let inspected = |spans: [(usize, usize); 2]| Inspection {
            tokens: [
                (word, 0, 6),
                (whitespace, 6, 7),
                (word, 7, 8),
                (whitespace, 8, 9),
                (word, 9, 15),
                (whitespace, 15, 16),
                (word, 16, 17),
                (whitespace, 17, 18),
                (word, 18, 24),
                (whitespace, 24, 25),
                (word, 25, 26),
            ]
            .into_iter()
            .map(|(kind, start, end)| Token {
                kind,
                span: Span::new(source, start, end).unwrap(),
            })
            .collect(),
            statements: spans
                .into_iter()
                .map(|(start, end)| Statement::plainImport {
                    module: Span::new(source, start, end).unwrap(),
                })
                .collect(),
            analysis: Analysis {
                findings: vec![],
                edits: vec![],
            },
        };
        // Both partitions leave the same prefix, gap and suffix around the apparent module names.
        let before = inspected([(7, 8), (16, 26)]);
        let after = inspected([(7, 17), (25, 26)]);
        validate(source, &before).unwrap();
        validate(source, &after).unwrap();
        assert!(!preservesSyntax(source, &before, source, &after));
    }
}

//! An inspector double supplies both honest and adversarial boundary proposals.
#[path = "Support/Script.rs"]
mod Support;
use EditSafety::{EditPlanner, Inspecting};
use Entities::{
    BoundaryRule::{self, *},
    Edit, Finding, Inspection, Revision, Span, Statement,
    TokenKind::{self, *},
};
use Support::{Script, snapshot};
use std::cell::Cell;

fn inspected(source: &str, parts: &[(TokenKind, usize, usize)]) -> Inspection {
    snapshot(source, parts, &[], &[])
}

fn propose(
    inspection: &mut Inspection,
    source: &str,
    identifier: &str,
    at: usize,
    from: usize,
    to: usize,
    replacement: &str,
) {
    inspection.analysis.findings.push(Finding {
        ruleID: identifier.into(),
        span: Span::new(source, at, at).unwrap(),
        message: "Boundary".into(),
    });
    inspection.analysis.edits.push(Edit {
        ruleID: identifier.into(),
        span: Span::new(source, from, to).unwrap(),
        replacement: replacement.into(),
    });
}

fn confirm(
    rule: BoundaryRule,
    source: &str,
    before: Inspection,
    expected: &str,
    after: Inspection,
) {
    let script = Script::new(vec![(source, Ok(before)), (expected, Ok(after))]);
    assert_eq!(
        EditPlanner::new(&script).boundaryRevision(source, rule),
        Ok(Revision {
            source: expected.into(),
            findings: vec![]
        })
    );
    script.assertComplete();
}

#[test]
fn eachAuthorizedBoundaryEditHasOneVerifiedRevision() {
    let original = "\u{feff}\r\n\tπ";
    let mut before = inspected(
        original,
        &[(unknown, 0, 3), (whitespace, 3, 6), (word, 6, 8)],
    );
    propose(&mut before, original, "leading_whitespace", 3, 3, 6, "");
    let output = "\u{feff}π";
    confirm(
        leadingWhitespace,
        original,
        before,
        output,
        inspected(output, &[(unknown, 0, 3), (word, 3, 5)]),
    );

    let original = "1\r\n\r\n";
    let mut before = inspected(original, &[(literal, 0, 1), (whitespace, 1, 5)]);
    propose(&mut before, original, "trailing_newline", 3, 3, 5, "");
    confirm(
        trailingNewline,
        original,
        before,
        "1\r\n",
        inspected("1\r\n", &[(literal, 0, 1), (whitespace, 1, 3)]),
    );

    for (rule, name, ending) in [
        (trailingNewline, "trailing_newline", "\n"),
        (linebreakAtEndOfFile, "linebreakAtEndOfFile", "\r\n"),
        (linebreakAtEndOfFile, "linebreakAtEndOfFile", "\r"),
    ] {
        let input = format!("a{ending}π");
        let end = 1 + ending.len();
        let pieces = [(word, 0, 1), (whitespace, 1, end), (word, end, end + 2)];
        let mut before = inspected(&input, &pieces);
        propose(&mut before, &input, name, end + 2, end + 2, end + 2, ending);
        let output = format!("{input}{ending}");
        let mut parts = pieces.to_vec();
        parts.push((whitespace, end + 2, end + 2 + ending.len()));
        confirm(rule, &input, before, &output, inspected(&output, &parts));
    }
}

#[test]
fn onlyLineEndingSpellingMayChangeInsideACommentOrLiteral() {
    let input = "/*π\r\na*/\r\"\"\"\r\nx\r\"\"\"";
    let output = "/*π\na*/\n\"\"\"\nx\n\"\"\"";
    let mut before = inspected(
        input,
        &[(comment, 0, 9), (whitespace, 9, 10), (literal, 10, 20)],
    );
    for (start, end) in [(4, 6), (9, 10), (13, 15), (16, 17)] {
        propose(&mut before, input, "linebreaks", start, start, end, "\n");
    }
    let after = inspected(
        output,
        &[(comment, 0, 8), (whitespace, 8, 9), (literal, 9, 18)],
    );
    confirm(linebreaks, input, before, output, after);
}

struct Once {
    first: Cell<Option<Inspection>>,
}

impl Inspecting for Once {
    fn inspect(&self, _: &str) -> Result<Inspection, String> {
        self.first
            .take()
            .ok_or_else(|| "Unexpected second inspection".into())
    }
}

fn reject(source: &str, rule: BoundaryRule, before: Inspection, reason: &str) {
    let inspector = Once {
        first: Cell::new(Some(before)),
    };
    assert_eq!(
        EditPlanner::new(&inspector).boundaryRevision(source, rule),
        Err(reason.into()),
        "{source:?}"
    );
    assert!(inspector.first.take().is_none());
}

#[test]
fn invalidProposalsNeverReachTheSecondInspection() {
    for (rule, name, source, point, from, to, text) in [
        (leadingWhitespace, "leading_whitespace", " a", 0, 0, 2, ""),
        (leadingWhitespace, "leading_whitespace", "  a", 0, 0, 1, ""),
        (leadingWhitespace, "leading_whitespace", "a b", 1, 1, 2, ""),
        (leadingWhitespace, "leading_whitespace", " a", 0, 0, 1, "x"),
        (leadingWhitespace, "leading_whitespace", "a", 0, 0, 0, ""),
        (leadingWhitespace, "leading_whitespace", " a", 1, 0, 1, ""),
        (trailingNewline, "trailing_newline", "a\r\n", 2, 2, 3, ""),
        (
            trailingNewline,
            "trailing_newline",
            "1\r\n\r\n",
            3,
            0,
            5,
            "",
        ),
        (trailingNewline, "trailing_newline", "a\n\n\n", 3, 3, 4, ""),
        (trailingNewline, "trailing_newline", "a\nx\n", 3, 2, 4, ""),
        (trailingNewline, "trailing_newline", "a\n\nb", 3, 2, 3, ""),
        (trailingNewline, "trailing_newline", "a\n\n", 1, 2, 3, ""),
        (trailingNewline, "trailing_newline", "a\n\n", 2, 2, 3, "\r"),
        (trailingNewline, "trailing_newline", "a", 1, 1, 1, "\r"),
        (trailingNewline, "trailing_newline", "a", 0, 1, 1, "\n"),
        (trailingNewline, "trailing_newline", "a", 1, 0, 0, "\n"),
        (trailingNewline, "trailing_newline", "a\r", 2, 2, 2, "\n"),
        (
            trailingNewline,
            "trailing_newline",
            "\u{feff}",
            3,
            3,
            3,
            "\n",
        ),
        (
            linebreakAtEndOfFile,
            "linebreakAtEndOfFile",
            "",
            0,
            0,
            0,
            "\n",
        ),
        (
            linebreakAtEndOfFile,
            "linebreakAtEndOfFile",
            "a",
            1,
            1,
            1,
            "\n\n",
        ),
        (
            linebreakAtEndOfFile,
            "linebreakAtEndOfFile",
            "a",
            1,
            0,
            1,
            "\n",
        ),
        (linebreaks, "linebreaks", "\r\n", 0, 0, 1, "\n"),
        (linebreaks, "linebreaks", "\n", 0, 0, 1, "\n"),
        (linebreaks, "linebreaks", "\r", 0, 0, 1, ""),
        (linebreaks, "linebreaks", "\r", 1, 0, 1, "\n"),
    ] {
        let mut before = if source.is_empty() {
            inspected(source, &[])
        } else {
            inspected(source, &[(unknown, 0, source.len())])
        };
        propose(&mut before, source, name, point, from, to, text);
        reject(source, rule, before, "Unauthorized file boundary edit");
    }
}

fn endingProposal() -> Inspection {
    let mut first = inspected("a", &[(word, 0, 1)]);
    propose(&mut first, "a", "trailing_newline", 1, 1, 1, "\n");
    first
}

#[test]
fn reportsNeedMatchingRuleIdentitiesAndValidPoints() {
    for change in 0..10 {
        let mut first = endingProposal();
        let analysis = &mut first.analysis;
        let reason = match change {
            0 => {
                analysis.edits.clear();
                "Inconsistent boundary reports"
            }
            1 => {
                analysis.findings.clear();
                "Inconsistent boundary reports"
            }
            2 => {
                propose(&mut first, "a", "trailing_newline", 1, 1, 1, "\n");
                "Inconsistent boundary reports"
            }
            3 => {
                first.statements.push(Statement::boundary);
                "Unexpected declarations in a boundary inspection"
            }
            4 => {
                first.tokens.clear();
                "Incomplete token stream"
            }
            _ => {
                match change {
                    5 => analysis.edits[0].ruleID = "linebreaks".into(),
                    6 => analysis.findings[0].ruleID = "linebreaks".into(),
                    7 => analysis.findings[0].span = Span::new("aa", 1, 2).unwrap(),
                    8 => analysis.edits[0].span = Span::new("aa", 1, 2).unwrap(),
                    _ => analysis.findings[0].span = Span::new("a", 0, 1).unwrap(),
                }
                "Unauthorized file boundary edit"
            }
        };
        reject("a", trailingNewline, first, reason);
        let script = Script::new(vec![(
            "a\n",
            Ok(inspected("a\n", &[(word, 0, 1), (whitespace, 1, 2)])),
        )]);
        assert_eq!(
            EditPlanner::new(&script).boundaryRevision("a\n", trailingNewline),
            Ok(Revision {
                source: "a\n".into(),
                findings: vec![]
            })
        );
        script.assertComplete();
    }
}

#[test]
fn aSecondScanMustRetainTokensAndReturnNoProposalsOrFindings() {
    for change in 0..7 {
        let mut second = inspected("a\n", &[(word, 0, 1), (whitespace, 1, 2)]);
        let reason = match change {
            0 => {
                second.tokens[0].kind = literal;
                "Changed significant tokens"
            }
            1 => {
                second.tokens[1].kind = unknown;
                "Changed significant tokens"
            }
            2 => {
                second.tokens.clear();
                "Incomplete token stream"
            }
            3 => {
                second.analysis.edits = endingProposal().analysis.edits;
                "Unstable boundary correction"
            }
            4 => {
                second.analysis.findings = endingProposal().analysis.findings;
                "Unstable boundary correction"
            }
            5 => {
                second.statements.push(Statement::boundary);
                "Unexpected declarations in a boundary inspection"
            }
            _ => {
                second = inspected("a\n", &[(word, 0, 2)]);
                "Changed significant tokens"
            }
        };
        let script = Script::new(vec![("a", Ok(endingProposal())), ("a\n", Ok(second))]);
        assert_eq!(
            EditPlanner::new(&script).boundaryRevision("a", trailingNewline),
            Err(reason.into())
        );
        script.assertComplete();
    }
    for (source, steps) in [
        ("a", vec![("a", Err("Scanner error".into()))]),
        (
            "a",
            vec![
                ("a", Ok(endingProposal())),
                ("a\n", Err("Scanner error".into())),
            ],
        ),
    ] {
        let script = Script::new(steps);
        assert_eq!(
            EditPlanner::new(&script).boundaryRevision(source, trailingNewline),
            Err("Scanner error".into())
        );
        script.assertComplete();
    }
}

#[test]
fn lineEndingsCannotOverlapOrOmitAChange() {
    for order in [vec![0], vec![0, 0], vec![1, 0], vec![0, 1, 1]] {
        let mut first = inspected("\r\r", &[(whitespace, 0, 2)]);
        for &at in &order {
            propose(&mut first, "\r\r", "linebreaks", at, at, at + 1, "\n");
        }
        let reason = if order.len() == 1 {
            "Incomplete line ending correction"
        } else {
            "Unauthorized file boundary edit"
        };
        reject("\r\r", linebreaks, first, reason);
    }
}

#[test]
fn generatedTerminalCutsNeverRemoveAValueOrSplitACRLF() {
    for count in 1..=40 {
        let source = format!("{}\r\n\r\n", "π".repeat(count));
        let end = 2 * count;
        for cut in [0, end - 2, end, end + 1, end + 3, end + 4] {
            let mut first = inspected(&source, &[(word, 0, end), (whitespace, end, end + 4)]);
            propose(
                &mut first,
                &source,
                "trailing_newline",
                end + 2,
                cut,
                end + 4,
                "",
            );
            reject(
                &source,
                trailingNewline,
                first,
                "Unauthorized file boundary edit",
            );
        }
        let mut first = inspected(&source, &[(word, 0, end), (whitespace, end, end + 4)]);
        propose(
            &mut first,
            &source,
            "trailing_newline",
            end + 2,
            end + 2,
            end + 4,
            "",
        );
        let output = format!("{}\r\n", "π".repeat(count));
        confirm(
            trailingNewline,
            &source,
            first,
            &output,
            inspected(&output, &[(word, 0, end), (whitespace, end, end + 2)]),
        );
    }
}

#[test]
fn changedTokenOwnershipCannotHideBehindValidLineEndings() {
    for (input, output, parts, revised) in [
        ("a\rb", "a\nb", vec![(word, 0, 3)], vec![(word, 0, 3)]),
        (
            "a\rb",
            "a\nb",
            vec![(comment, 0, 3)],
            vec![(comment, 0, 1), (whitespace, 1, 2), (comment, 2, 3)],
        ),
        (
            "a\r ",
            "a\n ",
            vec![(literal, 0, 3)],
            vec![(literal, 0, 2), (whitespace, 2, 3)],
        ),
        (
            "a\r ",
            "a\n ",
            vec![(word, 0, 1), (unknown, 1, 3)],
            vec![(word, 0, 1), (whitespace, 1, 3)],
        ),
    ] {
        let mut first = inspected(input, &parts);
        propose(&mut first, input, "linebreaks", 1, 1, 2, "\n");
        let second = inspected(output, &revised);
        let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
        assert_eq!(
            EditPlanner::new(&script).boundaryRevision(input, linebreaks),
            Err("Changed significant tokens".into())
        );
        script.assertComplete();
    }
}

#[test]
fn normalizationKeepsContentAndLayoutDistinctAndNeverChangesADelimiter() {
    for kind in [stringSegment, stringLayout, stringDelimiter, word, symbol] {
        for next in [stringSegment, stringLayout, stringDelimiter, word, symbol] {
            for (ending, finish) in [("\r", 2), ("\r\n", 3)] {
                let source = format!("x{ending}y");
                let mut before =
                    inspected(&source, &[(kind, 0, finish), (word, finish, finish + 1)]);
                propose(&mut before, &source, "linebreaks", 1, 1, finish, "\n");
                let result = "x\ny";
                let after = inspected(result, &[(next, 0, 2), (word, 2, 3)]);
                let script = Script::new(vec![(&source, Ok(before)), (result, Ok(after))]);
                let revision = EditPlanner::new(&script).boundaryRevision(&source, linebreaks);
                let expected = if kind == next && matches!(kind, stringSegment | stringLayout) {
                    Ok(Revision {
                        source: "x\ny".into(),
                        findings: vec![],
                    })
                } else {
                    Err("Changed significant tokens".into())
                };
                assert_eq!(revision, expected, "{kind:?} {next:?}");
                script.assertComplete();
            }
        }
    }
}

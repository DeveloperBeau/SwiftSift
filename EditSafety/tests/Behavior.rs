//! Invalid proposals never reach a second inspection or an output.
#[path = "Support/Script.rs"]
mod Support;

use EditSafety::EditPlanner;
use Entities::{Inspection, Span, Statement, TokenKind::*};
use Support::{Script, snapshot};

fn original() -> Inspection {
    snapshot(
        "let x=1",
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (symbol, 5, 6),
            (literal, 6, 7),
        ],
        &[(5, 6)],
        &[(5, 6)],
    )
}

fn corrected() -> Inspection {
    snapshot(
        "let x = 1",
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (whitespace, 5, 6),
            (symbol, 6, 7),
            (whitespace, 7, 8),
            (literal, 8, 9),
        ],
        &[(5, 8)],
        &[],
    )
}

fn rejectFirst(input: Inspection, reason: &str) {
    let script = Script::new(vec![("let x=1", Ok(input))]);
    assert_eq!(
        EditPlanner::new(&script).revision("let x=1").unwrap_err(),
        reason
    );
    script.assertComplete();
}

fn rejectSecond(result: Result<Inspection, String>, reason: &str) {
    let script = Script::new(vec![("let x=1", Ok(original())), ("let x = 1", result)]);
    assert_eq!(
        EditPlanner::new(&script).revision("let x=1").unwrap_err(),
        reason
    );
    script.assertComplete();
}

#[test]
fn missingReportsAndPhantomEditsCannotAuthorizeChanges() {
    let mut first = original();
    first.analysis.findings.clear();
    rejectFirst(first, "Inconsistent assignment findings");
    let mut first = original();
    first.analysis.edits.clear();
    rejectFirst(first, "Inconsistent assignment edits");
    let mut first = original();
    first.analysis.edits[0].span = Span::new("let x=1", 4, 6).unwrap();
    rejectFirst(first, "Inconsistent assignment edits");
    let mut first = original();
    first.analysis.edits[0].span = Span::new("let x=1", 5, 5).unwrap();
    rejectFirst(first, "Overlapping or unordered edits");
    let mut first = original();
    first.analysis.findings[0].ruleID = "duplicateImports".into();
    rejectFirst(first, "Inconsistent assignment findings");
    let mut first = original();
    first.statements[0] = Statement::boundary;
    rejectFirst(first, "Inconsistent assignment findings");
}

#[test]
fn onlyTheDeclaredRuleAndExactReplacementCanBeApplied() {
    for replacement in ["", "=", " == ", "\t=\t", " =\r\n", " = 1 //"] {
        let mut input = original();
        input.analysis.edits[0].replacement = replacement.into();
        rejectFirst(input, "Unauthorized assignment edit");
    }
    let mut input = original();
    input.analysis.edits[0].ruleID = "duplicateImports".into();
    rejectFirst(input, "Unauthorized assignment edit");
    let mut input = original();
    input.tokens[3].kind = literal;
    rejectFirst(input, "Missing assignment token");
}

#[test]
fn malformedRangesBlockAllOutputIncludingCleanResults() {
    let foreign = Span::new("0123456789", 9, 10).unwrap();
    let mut first = original();
    first.analysis.findings[0].span = foreign;
    rejectFirst(first, "Invalid finding range");
    let mut empty = original();
    empty.analysis.findings[0].span = Span::new("let x=1", 5, 5).unwrap();
    rejectFirst(empty, "Invalid finding range");
    let mut repeated = original();
    repeated
        .analysis
        .findings
        .push(repeated.analysis.findings[0].clone());
    rejectFirst(repeated, "Invalid finding range");
    let mut input = original();
    input.tokens[0].span = foreign;
    rejectFirst(input, "Invalid token range");
    let mut input = original();
    input.tokens[0].kind = whitespace;
    rejectFirst(input, "Invalid token stream");
    let mut input = original();
    input.tokens.insert(0, input.tokens[0]);
    input.tokens[0].span = Span::new("let x=1", 0, 0).unwrap();
    rejectFirst(input, "Invalid token stream");
    let mut input = original();
    input.tokens.insert(0, input.tokens[0]);
    rejectFirst(input, "Invalid token stream");
    let mut input = original();
    input.tokens.remove(1);
    rejectFirst(input, "Invalid token stream");
    let mut input = corrected();
    input.tokens.pop();
    rejectSecond(Ok(input), "Incomplete token stream");
    let mut input = original();
    input
        .statements
        .push(Statement::plainImport { module: foreign });
    rejectFirst(input, "Invalid declaration range");
    let mut input = original();
    input.statements.push(input.statements[0]);
    rejectFirst(input, "Invalid declaration range");
    let mut input = original();
    let other = "let =12";
    input.statements[0] = Statement::binding {
        separator: Entities::AssignmentSeparator::new(other, Span::new(other, 4, 5).unwrap())
            .unwrap(),
    };
    rejectFirst(input, "Invalid assignment separator");
    let mut input = original();
    input.statements[0] = corrected().statements[0];
    rejectFirst(input, "Invalid assignment separator");
}

#[test]
fn eachInspectionErrorStopsThePlanWithoutRetry() {
    let script = Script::new(vec![("let x=1", Err("Malformed input".into()))]);
    assert_eq!(
        EditPlanner::new(&script).revision("let x=1").unwrap_err(),
        "Malformed input"
    );
    script.assertComplete();
    rejectSecond(Err("Parse failed".into()), "Parse failed");
    rejectSecond(Ok(original()), "Unstable second pass");
    let mut changed = corrected();
    changed.tokens[2].kind = literal;
    rejectSecond(Ok(changed), "Changed source tokens or declarations");
    let mut changed = corrected();
    changed.statements.clear();
    rejectSecond(Ok(changed), "Changed source tokens or declarations");
    let mut changed = corrected();
    changed.statements[0] = Statement::boundary;
    rejectSecond(Ok(changed), "Changed source tokens or declarations");
}

#[test]
fn generatedOverlapsReversedEditsAndForeignSpansAreRejected() {
    for start in 0..=9 {
        for end in start..=10 {
            let mut input = original();
            let mut extra = input.analysis.edits[0].clone();
            extra.span = Span::new("0123456789", start, end).unwrap();
            input.analysis.edits.push(extra);
            rejectFirst(
                input,
                if start < 6 || start == end {
                    "Overlapping or unordered edits"
                } else {
                    "Inconsistent assignment edits"
                },
            );
        }
    }
    let mut input = original();
    input.analysis.edits[0].span = Span::new("0123456789", 8, 10).unwrap();
    rejectFirst(input, "Inconsistent assignment edits");
}

#[test]
fn noPartialGapOrDetachedSignCanCountAsAWholeSeparator() {
    let source = "let x  =  1";
    for partial in [(7, 8), (5, 9), (6, 10), (6, 9)] {
        let input = snapshot(
            source,
            &[
                (word, 0, 3),
                (whitespace, 3, 4),
                (word, 4, 5),
                (whitespace, 5, 7),
                (symbol, 7, 8),
                (whitespace, 8, 10),
                (literal, 10, 11),
            ],
            &[partial],
            &[partial],
        );
        let script = Script::new(vec![(source, Ok(input))]);
        assert_eq!(
            EditPlanner::new(&script).revision(source).unwrap_err(),
            "Incomplete assignment separator"
        );
        script.assertComplete();
    }
    let mut second = corrected();
    second.statements[0] = Statement::binding {
        separator: Entities::AssignmentSeparator::new(
            "let x = 1",
            Span::new("let x = 1", 6, 7).unwrap(),
        )
        .unwrap(),
    };
    rejectSecond(Ok(second), "Incomplete assignment separator");
    for (source, start) in [("=", 0), ("x=", 1), ("=1", 0), ("x=\n", 1), ("\r=1", 1)] {
        let part = (start, start + 1);
        let input = snapshot(source, &[(symbol, 0, source.len())], &[part], &[part]);
        let script = Script::new(vec![(source, Ok(input))]);
        assert_eq!(
            EditPlanner::new(&script).revision(source).unwrap_err(),
            "Incomplete assignment separator"
        );
        script.assertComplete();
    }
}

#[test]
fn unexpectedReportsAndWrongDeclarationPositionsStopVerification() {
    let mut input = corrected();
    input.analysis.findings.push(Entities::Finding {
        message: "A".into(),
        ruleID: "duplicateImports".into(),
        span: Span::new("let x = 1", 4, 5).unwrap(),
    });
    rejectSecond(Ok(input), "Invalid import finding");
    let mut input = original();
    input.statements.insert(
        0,
        Statement::plainImport {
            module: Span::new("let x=1", 0, 0).unwrap(),
        },
    );
    rejectFirst(input, "Invalid declaration range");
    let mut updated = corrected();
    updated.statements.push(Statement::boundary);
    rejectSecond(Ok(updated), "Changed source tokens or declarations");
}

#[test]
fn aLaterSignCannotStandInForAnUnclassifiedAssignment() {
    let source = "let x=1\nlet y=2";
    let input = snapshot(
        source,
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (literal, 5, 6),
            (literal, 6, 7),
            (whitespace, 7, 8),
            (word, 8, 11),
            (whitespace, 11, 12),
            (word, 12, 13),
            (symbol, 13, 14),
            (literal, 14, 15),
        ],
        &[(5, 6)],
        &[(5, 6)],
    );
    let script = Script::new(vec![(source, Ok(input))]);
    assert_eq!(
        EditPlanner::new(&script).revision(source).unwrap_err(),
        "Missing assignment token"
    );
    script.assertComplete();
}

#[test]
fn equalTokenCountsCannotHideChangesToTokenText() {
    let source = "let x = 1";
    let mut updated = corrected();
    updated.tokens[0].span = Span::new(source, 0, 4).unwrap();
    updated.tokens.remove(1);
    rejectSecond(Ok(updated), "Changed source tokens or declarations");
    let mut input = original();
    input.tokens[3].kind = comment;
    rejectFirst(input, "Missing assignment token");
}

#[test]
fn aSymbolContainingTheSignAndItsGapsCannotAuthorizeTheEdit() {
    let source = "let x  =  1";
    let input = snapshot(
        source,
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (symbol, 5, 8),
            (whitespace, 8, 10),
            (literal, 10, 11),
        ],
        &[(5, 10)],
        &[(5, 10)],
    );
    let script = Script::new(vec![(source, Ok(input))]);
    assert_eq!(
        EditPlanner::new(&script).revision(source).unwrap_err(),
        "Missing assignment token"
    );
    script.assertComplete();
}

#[test]
fn anEarlierSignCannotStandInForAnUnclassifiedAssignment() {
    let source = "let a = 1\nlet b=2";
    let input = snapshot(
        source,
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (whitespace, 5, 6),
            (symbol, 6, 7),
            (whitespace, 7, 8),
            (literal, 8, 9),
            (whitespace, 9, 10),
            (word, 10, 13),
            (whitespace, 13, 14),
            (word, 14, 15),
            (literal, 15, 16),
            (literal, 16, 17),
        ],
        &[(5, 8), (15, 16)],
        &[(15, 16)],
    );
    let script = Script::new(vec![(source, Ok(input))]);
    assert_eq!(
        EditPlanner::new(&script).revision(source).unwrap_err(),
        "Missing assignment token"
    );
    script.assertComplete();
}

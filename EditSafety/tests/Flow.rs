//! Handwritten stream and result pairs verify the whole revision contract.
#[path = "Support/Script.rs"]
mod Support;
use EditSafety::EditPlanner;
use Entities::{Finding, Inspection, Revision, Span, Statement, TokenKind::*};
use Support::{Script, snapshot};

#[test]
fn twoEditsPreserveCommentsBOMUnicodeCRLFAndTheFinalByte() {
    let input = "\u{feff}let π=1\r\n// x=y\r\nvar b\t=  2";
    let output = "\u{feff}let π = 1\r\n// x=y\r\nvar b = 2";
    let first = snapshot(
        input,
        &[
            (unknown, 0, 3),
            (word, 3, 6),
            (whitespace, 6, 7),
            (word, 7, 9),
            (symbol, 9, 10),
            (literal, 10, 11),
            (whitespace, 11, 13),
            (comment, 13, 19),
            (whitespace, 19, 21),
            (word, 21, 24),
            (whitespace, 24, 25),
            (word, 25, 26),
            (whitespace, 26, 27),
            (symbol, 27, 28),
            (whitespace, 28, 30),
            (literal, 30, 31),
        ],
        &[(9, 10), (26, 30)],
        &[(9, 10), (26, 30)],
    );
    let second = snapshot(
        output,
        &[
            (unknown, 0, 3),
            (word, 3, 6),
            (whitespace, 6, 7),
            (word, 7, 9),
            (whitespace, 9, 10),
            (symbol, 10, 11),
            (whitespace, 11, 12),
            (literal, 12, 13),
            (whitespace, 13, 15),
            (comment, 15, 21),
            (whitespace, 21, 23),
            (word, 23, 26),
            (whitespace, 26, 27),
            (word, 27, 28),
            (whitespace, 28, 29),
            (symbol, 29, 30),
            (whitespace, 30, 31),
            (literal, 31, 32),
        ],
        &[(9, 12), (28, 31)],
        &[],
    );
    let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
    let revised = EditPlanner::new(&script).revision(input).unwrap();
    assert_eq!(
        revised,
        Revision {
            source: output.into(),
            findings: vec![]
        }
    );
    script.assertComplete();
}

fn mixed() -> (&'static str, &'static str, Inspection, Inspection) {
    let input = "import A\nlet x=1\nimport B\nimport B\n";
    let output = "import A\nlet x = 1\nimport B\nimport B\n";
    let mut first = snapshot(
        input,
        &[
            (word, 0, 6),
            (whitespace, 6, 7),
            (word, 7, 8),
            (whitespace, 8, 9),
            (word, 9, 12),
            (whitespace, 12, 13),
            (word, 13, 14),
            (symbol, 14, 15),
            (literal, 15, 16),
            (whitespace, 16, 17),
            (word, 17, 23),
            (whitespace, 23, 24),
            (word, 24, 25),
            (whitespace, 25, 26),
            (word, 26, 32),
            (whitespace, 32, 33),
            (word, 33, 34),
            (whitespace, 34, 35),
        ],
        &[(14, 15)],
        &[(14, 15)],
    );
    let mut second = snapshot(
        output,
        &[
            (word, 0, 6),
            (whitespace, 6, 7),
            (word, 7, 8),
            (whitespace, 8, 9),
            (word, 9, 12),
            (whitespace, 12, 13),
            (word, 13, 14),
            (whitespace, 14, 15),
            (symbol, 15, 16),
            (whitespace, 16, 17),
            (literal, 17, 18),
            (whitespace, 18, 19),
            (word, 19, 25),
            (whitespace, 25, 26),
            (word, 26, 27),
            (whitespace, 27, 28),
            (word, 28, 34),
            (whitespace, 34, 35),
            (word, 35, 36),
            (whitespace, 36, 37),
        ],
        &[(14, 17)],
        &[],
    );
    for (inspection, text, offset) in [(&mut first, input, 0), (&mut second, output, 2)] {
        inspection.statements.insert(
            0,
            Statement::plainImport {
                module: Span::new(text, 7, 8).unwrap(),
            },
        );
        for start in [24 + offset, 33 + offset] {
            inspection.statements.push(Statement::plainImport {
                module: Span::new(text, start, start + 1).unwrap(),
            });
        }
        inspection.analysis.findings.push(Finding {
            ruleID: "duplicateImports".into(),
            span: Span::new(text, 33 + offset, 34 + offset).unwrap(),
            message: "Repeated B".into(),
        });
    }
    (input, output, first, second)
}

#[test]
fn finalDiagnosticsUseTheReparsedOffsetsAndNeverDeleteAnImport() {
    let (input, output, first, second) = mixed();
    let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
    let result = EditPlanner::new(&script).revision(input).unwrap();
    assert_eq!(result.source, output);
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].ruleID, "duplicateImports");
    assert_eq!(result.findings[0].message, "Repeated B");
    assert_eq!(
        (
            result.findings[0].span.start(),
            result.findings[0].span.end()
        ),
        (35, 36)
    );
    script.assertComplete();
}

#[test]
fn cleanAndDiagnosticOnlySourcesNeedOneInspection() {
    let source = "import A\nimport A";
    let first = Span::new(source, 7, 8).unwrap();
    let last = Span::new(source, 16, 17).unwrap();
    let mut input = snapshot(
        source,
        &[
            (word, 0, 6),
            (whitespace, 6, 7),
            (word, 7, 8),
            (whitespace, 8, 9),
            (word, 9, 15),
            (whitespace, 15, 16),
            (word, 16, 17),
        ],
        &[],
        &[],
    );
    input.statements.extend([
        Statement::plainImport { module: first },
        Statement::plainImport { module: last },
    ]);
    input.analysis.findings.push(Finding {
        ruleID: "duplicateImports".into(),
        message: "Duplicate".into(),
        span: last,
    });
    let script = Script::new(vec![
        (source, Ok(input)),
        ("", Ok(snapshot("", &[], &[], &[]))),
    ]);
    let planner = EditPlanner::new(&script);
    let revision = planner.revision(source).unwrap();
    assert_eq!(revision.source, source);
    assert_eq!(revision.findings.len(), 1);
    assert_eq!(revision.findings[0].message, "Duplicate");
    assert_eq!(
        planner.revision("").unwrap(),
        Revision {
            source: String::new(),
            findings: vec![]
        }
    );
    script.assertComplete();
}

#[test]
fn secondInspectionMustKeepEachWarningOnTheSameImport() {
    for change in 0..8 {
        let (input, output, first, mut second) = mixed();
        let reports = &mut second.analysis.findings;
        let expected = match change {
            0 => {
                reports.clear();
                "Changed import findings"
            }
            1 => {
                reports[0].span = Span::new(output, 33, 34).unwrap();
                "Invalid import finding"
            }
            2 => {
                reports[0].span = Span::new(output, 26, 27).unwrap();
                "Changed import findings"
            }
            3 => {
                reports[0].ruleID = "differentRule".into();
                "Changed import findings"
            }
            4 => {
                reports[0].message = "Changed".into();
                "Changed import findings"
            }
            5 => {
                let mut extra = reports[0].clone();
                extra.span = Span::new(output, 7, 8).unwrap();
                reports.insert(0, extra);
                "Changed import findings"
            }
            6 => {
                second.statements[0] = Statement::plainImport {
                    module: Span::new(output, 7, 9).unwrap(),
                };
                "Changed source tokens or declarations"
            }
            _ => {
                second.statements[0] = Statement::plainImport {
                    module: Span::new(output, 0, 6).unwrap(),
                };
                "Changed source tokens or declarations"
            }
        };
        let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
        assert_eq!(
            EditPlanner::new(&script).revision(input).unwrap_err(),
            expected
        );
        script.assertComplete();
    }
}

#[test]
fn generatedGapsInterleaveCorrectionsAndCleanSources() {
    let output = "let x = 1";
    for count in 1..=96 {
        let left = if count % 2 == 0 { "\t" } else { " " }.repeat(count);
        let right = " ".repeat(count);
        let input = format!("let x{left}={right}1");
        let sign = 5 + count;
        let last = sign + 1 + count;
        let span = [(5, last)];
        let first = snapshot(
            &input,
            &[
                (word, 0, 3),
                (whitespace, 3, 4),
                (word, 4, 5),
                (whitespace, 5, sign),
                (symbol, sign, sign + 1),
                (whitespace, sign + 1, last),
                (literal, last, last + 1),
            ],
            &span,
            if count == 1 { &[] } else { &span },
        );
        let clean = || {
            snapshot(
                output,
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
        };
        let mut steps = vec![(input.as_str(), Ok(first))];
        if count != 1 {
            steps.push((output, Ok(clean())));
        }
        steps.push((output, Ok(clean())));
        let script = Script::new(steps);
        let planner = EditPlanner::new(&script);
        for text in [input.as_str(), output] {
            assert_eq!(
                planner.revision(text).unwrap(),
                Revision {
                    source: output.into(),
                    findings: vec![]
                }
            );
        }
        script.assertComplete();
    }
}

#[test]
fn aCanonicalBindingAndARegionBeforeAnEditKeepTheirSigns() {
    let input = "let a = 1\n#if A\nlet b=2\n#endif\nlet c=3";
    let output = "let a = 1\n#if A\nlet b=2\n#endif\nlet c = 3";
    let mut parts = vec![
        (word, 0, 3),
        (whitespace, 3, 4),
        (word, 4, 5),
        (whitespace, 5, 6),
        (symbol, 6, 7),
        (whitespace, 7, 8),
        (literal, 8, 9),
        (whitespace, 9, 10),
        (symbol, 10, 13),
        (whitespace, 13, 14),
        (word, 14, 15),
        (whitespace, 15, 16),
        (word, 16, 19),
        (whitespace, 19, 20),
        (word, 20, 21),
        (symbol, 21, 22),
        (literal, 22, 23),
        (whitespace, 23, 24),
        (symbol, 24, 30),
        (whitespace, 30, 31),
        (word, 31, 34),
        (whitespace, 34, 35),
        (word, 35, 36),
    ];
    parts.extend([(symbol, 36, 37), (literal, 37, 38)]);
    let mut first = snapshot(input, &parts, &[(5, 8), (36, 37)], &[(36, 37)]);
    first.statements.insert(1, Statement::boundary);
    parts.truncate(parts.len() - 2);
    parts.extend([
        (whitespace, 36, 37),
        (symbol, 37, 38),
        (whitespace, 38, 39),
        (literal, 39, 40),
    ]);
    let mut second = snapshot(output, &parts, &[(5, 8), (36, 39)], &[]);
    second.statements.insert(1, Statement::boundary);
    let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
    assert_eq!(
        EditPlanner::new(&script).revision(input).unwrap(),
        Revision {
            source: output.into(),
            findings: vec![]
        }
    );
    script.assertComplete();
}

#[test]
fn anImportCannotMoveToTheSameSpellingInsideAComment() {
    let input = "import A // A\nlet x=1";
    let output = "import A // A\nlet x = 1";
    let prefix = [
        (word, 0, 6),
        (whitespace, 6, 7),
        (word, 7, 8),
        (whitespace, 8, 9),
        (comment, 9, 13),
        (whitespace, 13, 14),
        (word, 14, 17),
        (whitespace, 17, 18),
        (word, 18, 19),
    ];
    let mut before = prefix.to_vec();
    before.extend([(symbol, 19, 20), (literal, 20, 21)]);
    let mut after = prefix.to_vec();
    after.extend([
        (whitespace, 19, 20),
        (symbol, 20, 21),
        (whitespace, 21, 22),
        (literal, 22, 23),
    ]);
    let mut first = snapshot(input, &before, &[(19, 20)], &[(19, 20)]);
    let mut second = snapshot(output, &after, &[(19, 22)], &[]);
    first.statements.insert(
        0,
        Statement::plainImport {
            module: Span::new(input, 7, 8).unwrap(),
        },
    );
    second.statements.insert(
        0,
        Statement::plainImport {
            module: Span::new(output, 12, 13).unwrap(),
        },
    );
    let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
    assert_eq!(
        EditPlanner::new(&script).revision(input).unwrap_err(),
        "Changed source tokens or declarations"
    );
    script.assertComplete();
}

#[test]
fn anUnchangedLastBindingCannotHideAFirstBindingMovedIntoACondition() {
    let input = "let x=1\n#if A\nlet b = 2\n#endif\nlet c = 3";
    let output = "let x = 1\n#if A\nlet b = 2\n#endif\nlet c = 3";
    let mut first = snapshot(
        input,
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (symbol, 5, 6),
            (literal, 6, 7),
            (whitespace, 7, 8),
            (symbol, 8, 11),
            (whitespace, 11, 12),
            (word, 12, 13),
            (whitespace, 13, 14),
            (word, 14, 17),
            (whitespace, 17, 18),
            (word, 18, 19),
            (whitespace, 19, 20),
            (symbol, 20, 21),
            (whitespace, 21, 22),
            (literal, 22, 23),
            (whitespace, 23, 24),
            (symbol, 24, 30),
            (whitespace, 30, 31),
            (word, 31, 34),
            (whitespace, 34, 35),
            (word, 35, 36),
            (whitespace, 36, 37),
            (symbol, 37, 38),
            (whitespace, 38, 39),
            (literal, 39, 40),
        ],
        &[(5, 6), (36, 39)],
        &[(5, 6)],
    );
    first.statements.insert(1, Statement::boundary);
    let mut second = snapshot(
        output,
        &[
            (word, 0, 3),
            (whitespace, 3, 4),
            (word, 4, 5),
            (whitespace, 5, 6),
            (symbol, 6, 7),
            (whitespace, 7, 8),
            (literal, 8, 9),
            (whitespace, 9, 10),
            (symbol, 10, 13),
            (whitespace, 13, 14),
            (word, 14, 15),
            (whitespace, 15, 16),
            (word, 16, 19),
            (whitespace, 19, 20),
            (word, 20, 21),
            (whitespace, 21, 22),
            (symbol, 22, 23),
            (whitespace, 23, 24),
            (literal, 24, 25),
            (whitespace, 25, 26),
            (symbol, 26, 32),
            (whitespace, 32, 33),
            (word, 33, 36),
            (whitespace, 36, 37),
            (word, 37, 38),
            (whitespace, 38, 39),
            (symbol, 39, 40),
            (whitespace, 40, 41),
            (literal, 41, 42),
        ],
        &[(21, 24), (38, 41)],
        &[],
    );
    second.statements.insert(1, Statement::boundary);
    // The final binding keeps the suffix identical, so only the intervening bytes expose the move.
    let script = Script::new(vec![(input, Ok(first)), (output, Ok(second))]);
    assert_eq!(
        EditPlanner::new(&script).revision(input).unwrap_err(),
        "Changed source tokens or declarations"
    );
    script.assertComplete();
}

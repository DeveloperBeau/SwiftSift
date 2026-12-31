//! Exact keyword roles, original ranges and bounded diagnostic counts.
use Entities::{
    Analysis,
    DiagnosticRule::{self, *},
    Finding, Span, Token,
    TokenKind::{self, *},
};
use Rules::Rules;

fn analyze(parts: &[(TokenKind, &str)], rule: DiagnosticRule) -> Result<Analysis, String> {
    let source = parts.iter().map(|part| part.1).collect::<String>();
    let mut offset = 0;
    let mut tokens = Vec::new();
    for (kind, text) in parts {
        let end = offset + text.len();
        tokens.push(Token {
            kind: *kind,
            span: Span::new(&source, offset, end).unwrap(),
        });
        offset = end;
    }
    Rules.diagnosticAnalysis(&source, &tokens, rule)
}

fn positions(parts: &[(TokenKind, &str)], rule: DiagnosticRule, expected: &[(usize, usize)]) {
    let answer = analyze(parts, rule);
    assert!(answer.is_ok(), "{rule:?} {answer:?}");
    let result = answer.unwrap();
    assert!(result.edits.is_empty());
    let (id, message) = match rule {
        forceCast => ("force_cast", "Force casts should be avoided"),
        forceTry => ("force_try", "Force tries should be avoided"),
        fallthrough => ("fallthrough", "Fallthrough should be avoided"),
    };
    let source = parts.iter().map(|part| part.1).collect::<String>();
    let reports: Vec<_> = expected
        .iter()
        .map(|&(start, end)| Finding {
            ruleID: id.into(),
            message: message.into(),
            span: Span::new(&source, start, end).unwrap(),
        })
        .collect();
    assert_eq!(result.findings, reports, "{source} {rule:?}");
}

#[test]
fn oneSelectionFindsOnlyItsOwnKeywordsInOrder() {
    let input = [
        (word, "try"),
        (symbol, "!"),
        (whitespace, " "),
        (word, "π"),
        (whitespace, " "),
        (word, "as"),
        (symbol, "!"),
        (whitespace, " "),
        (word, "T"),
        (whitespace, "\n"),
        (word, "fallthrough"),
        (whitespace, "\n"),
        (word, "try"),
        (symbol, "!"),
        (whitespace, " "),
        (word, "x"),
        (whitespace, " "),
        (word, "as"),
        (symbol, "!"),
        (whitespace, " "),
        (word, "U"),
    ];
    positions(&input, forceTry, &[(0, 3), (26, 29)]);
    positions(&input, forceCast, &[(8, 10), (33, 35)]);
    positions(&input, fallthrough, &[(14, 25)]);
    for rule in [forceTry, forceCast, fallthrough] {
        positions(&[], rule, &[]);
    }
}

#[test]
fn matchingWordsRequireARealBangWithNoGap() {
    for (rule, name, end) in [(forceCast, "as", 4), (forceTry, "try", 5)] {
        let check =
            |middle: &[(TokenKind, &str)], mark: (TokenKind, &str), expected: &[(usize, usize)]| {
                let mut parts = vec![(word, "x"), (whitespace, " "), (word, name)];
                parts.extend_from_slice(middle);
                parts.extend([mark, (word, "T")]);
                positions(&parts, rule, expected);
            };
        for width in [1, 2, 4, 8, 16, 127, 4096] {
            let gap = " ".repeat(width);
            let note = format!("/*{}*/", "π".repeat(width));
            check(&[], (symbol, "!"), &[(2, end)]);
            check(&[(whitespace, &gap)], (symbol, "!"), &[]);
            check(&[(comment, &note)], (symbol, "!"), &[]);
            check(&[], (word, "!"), &[]);
            check(&[], (symbol, "?"), &[]);
            check(&[], (symbol, "!="), &[]);
            check(&[], (symbol, "!"), &[(2, end)]);
        }
        positions(&[(word, "x"), (whitespace, " "), (word, name)], rule, &[]);
        positions(
            &[(word, "x"), (symbol, "."), (word, name), (symbol, "!")],
            rule,
            &[],
        );
        positions(
            &[
                (word, "x"),
                (whitespace, " "),
                (literal, name),
                (symbol, "!"),
            ],
            rule,
            &[],
        );
    }
}

#[test]
fn sourceValidationPrecedesEverySelectedLintFinding() {
    for rule in [forceTry, forceCast, fallthrough] {
        assert_eq!(
            Rules.diagnosticAnalysis("try!", &[], rule),
            Err("Incomplete token stream".into())
        );
        assert_eq!(
            analyze(&[(whitespace, "x")], rule),
            Err("Invalid token stream".into())
        );
        for invalid in ["\u{feff}\u{feff}x", "\0", "\u{b}", "\u{c}"] {
            assert_eq!(
                analyze(&[(unknown, invalid)], rule),
                Err("Unsupported source control character".into())
            );
        }
        for _ in 0..2 {
            positions(&[(stringSegment, "// swiftlint:disable all")], rule, &[]);
            assert_eq!(
                analyze(&[(comment, "// swiftlint:disable all")], rule),
                Err("Unsupported rule directive in a comment".into())
            );
            positions(&[(comment, "// swiftformat:disable all")], rule, &[]);
        }
    }
}

#[test]
fn theDiagnosticLimitRejectsOneExtraReportWithoutReturningAPrefix() {
    for count in [65_536, 65_537, 1] {
        let input = [
            (word, "try"),
            (symbol, "!"),
            (word, "x"),
            (whitespace, "\n"),
        ]
        .repeat(count);
        let result = analyze(&input, forceTry);
        if count == 65_537 {
            assert_eq!(result, Err("Too many lint findings".into()));
        } else {
            assert!(result.is_ok(), "{count} reports must fit");
            let checked = result.unwrap();
            assert_eq!(checked.findings.len(), count);
            assert_eq!(
                checked.findings.last().unwrap().span.start(),
                (count - 1) * 6
            );
            assert!(checked.edits.is_empty());
        }
    }
}

#[test]
fn closedScopesCanBeReusedAndTheNestingLimitHasAnExactBoundary() {
    for count in [1, 1024, 1025, 1024] {
        let mut parts = vec![(symbol, "("); count];
        parts.extend([(word, "try"), (symbol, "!"), (word, "f")]);
        parts.extend(vec![(symbol, ")"); count]);
        if count == 1025 {
            assert_eq!(analyze(&parts, forceTry), Err("Lint nesting limit".into()));
        } else {
            positions(&parts, forceTry, &[(count, count + 3)]);
        }
    }
    positions(&[(symbol, "["), (symbol, "]")].repeat(2048), forceCast, &[]);
}

#[test]
fn scopeRolesEndAtTheirOwnCloserAndNeverHideTheNextStatement() {
    for (opening, closing) in [("(", ")"), ("[", "]"), ("{", "}")] {
        for count in [1, 2, 16, 128, 512, 1023] {
            let mut input = vec![(symbol, opening); count];
            input.extend([(word, "x"), (symbol, "."), (word, "fallthrough")]);
            input.extend(vec![(symbol, closing); count]);
            input.extend([(whitespace, "\n"), (word, "fallthrough")]);
            let start = 14 + count * 2;
            positions(&input, fallthrough, &[(start, start + 11)]);
        }
    }
    let choices = [
        (word, "enum"),
        (whitespace, " "),
        (word, "E"),
        (whitespace, " "),
        (symbol, "{"),
        (word, "case"),
        (whitespace, " "),
        (word, "x"),
        (symbol, ","),
        (word, "fallthrough"),
        (symbol, "}"),
        (whitespace, "\n"),
        (word, "case"),
        (whitespace, " "),
        (word, "fallthrough"),
    ];
    positions(&choices, fallthrough, &[(33, 44)]);
}

#[test]
fn memberNamesAndParameterLabelsHaveNoEffectOnTheirArgumentExpressions() {
    for name in [
        "try",
        "as",
        "fallthrough",
        "init",
        "let",
        "var",
        "subscript",
    ] {
        let mut input = vec![(word, "x"), (symbol, "."), (comment, "/*c*/"), (word, name)];
        input.extend([
            (symbol, "("),
            (word, "try"),
            (symbol, "!"),
            (word, "g"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, ")"),
        ]);
        let start = 8 + name.len();
        positions(&input, forceTry, &[(start, start + 3)]);
        positions(&input, forceCast, &[]);
        positions(&input, fallthrough, &[]);
    }
    for name in ["init", "subscript"] {
        let params = [
            (word, name),
            (symbol, "("),
            (word, "fallthrough"),
            (whitespace, " "),
            (word, "v"),
            (symbol, ":"),
            (word, "T"),
            (symbol, "="),
            (word, "try"),
            (symbol, "!"),
            (word, "g"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, ")"),
        ];
        positions(&params, fallthrough, &[]);
        let start = name.len() + 17;
        positions(&params, forceTry, &[(start, start + 3)]);
    }
}

#[test]
fn malformedStreamsFailBeforeTheirApparentFindingsCanEscape() {
    let input = "try! f() as! T\nfallthrough\n";
    let token = |kind, start, end| Token {
        kind,
        span: Span::new(input, start, end).unwrap(),
    };
    let prefix = [token(word, 0, 3), token(symbol, 3, 4)];
    for bad in [
        token(word, 3, input.len()),
        token(whitespace, 4, input.len()),
        token(word, 4, 4),
        token(word, 5, input.len()),
    ] {
        for rule in [forceTry, forceCast, fallthrough] {
            let stream = [prefix[0], prefix[1], bad];
            assert_eq!(
                Rules.diagnosticAnalysis(input, &stream, rule),
                Err("Invalid token stream".into())
            );
        }
    }
    let invalid = Token {
        kind: word,
        span: Span::new("longer", 0, 6).unwrap(),
    };
    assert_eq!(
        Rules.diagnosticAnalysis("try!", &[invalid], forceTry),
        Err("Invalid token range".into())
    );
}

#[test]
fn conditionalAccessHasABoundedStackAndKeepsOnlyItsOwnOperand() {
    for depth in [1, 2, 32, 1024, 1025, 1024] {
        let mut source = vec![(word, "v"), (whitespace, "\n")];
        for _ in 0..depth {
            source.extend([
                (symbol, "#if"),
                (whitespace, " "),
                (word, "A"),
                (whitespace, "\n"),
            ]);
        }
        source.extend([(symbol, "."), (word, "x"), (whitespace, "\n")]);
        for _ in 0..depth {
            source.extend([(symbol, "#endif"), (whitespace, "\n")]);
        }
        source.extend([(word, "as"), (symbol, "!"), (whitespace, " "), (word, "T")]);
        if depth == 1025 {
            assert_eq!(
                analyze(&source, forceCast),
                Err("Lint condition limit".into())
            );
        } else {
            let start = 5 + 13 * depth;
            positions(&source, forceCast, &[(start, start + 2)]);
            positions(&source[2..], forceCast, &[]);
        }
    }
    let mut series = [
        (symbol, "#if"),
        (whitespace, "\n"),
        (symbol, "#endif"),
        (whitespace, "\n"),
    ]
    .repeat(2048);
    series.extend([(word, "as"), (symbol, "!")]);
    positions(&series, forceCast, &[]);
}

#[test]
fn theClosingPatternDelimiterProvidesAnOperandEvenWithoutABody() {
    for width in [1, 2, 3, 7, 31, 128] {
        let marks = "#".repeat(width);
        for (body, bytes) in [
            ("", 0),
            ("try! v as! Int fallthrough", 26),
            ("π", 2),
            ("fallthrough", 11),
        ] {
            let mut pattern = vec![(patternDelimiter, marks.as_str()), (patternDelimiter, "/")];
            if !body.is_empty() {
                pattern.push((literal, body));
            }
            pattern.extend([(patternDelimiter, "/"), (patternDelimiter, marks.as_str())]);
            for rule in [forceCast, forceTry, fallthrough] {
                positions(&pattern, rule, &[]);
            }
            let offset = 3 + 2 * width + bytes;
            for (mark, expected) in [("!", true), ("?", false), ("!", true)] {
                let mut expression = pattern.clone();
                expression.extend([
                    (whitespace, " "),
                    (word, "as"),
                    (symbol, mark),
                    (whitespace, " "),
                    (word, "T"),
                ]);
                let span = [(offset, offset + 2)];
                positions(&expression, forceCast, if expected { &span } else { &[] });
                positions(&expression, forceTry, &[]);
                positions(&expression, fallthrough, &[]);
            }
        }
    }
}

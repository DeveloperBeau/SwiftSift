//! Keyword and call roles, original ranges and bounded diagnostic counts.
#[path = "Support/Calls.rs"]
mod Calls;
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
        legacyRandom => (
            "legacy_random",
            "Prefer using `type.random(in:)` over legacy functions",
        ),
        legacyUigraphicsFunction => (
            "legacy_uigraphics_function",
            "Prefer using `UIGraphicsImageRenderer` over legacy functions",
        ),
        xctfailMessage => (
            "xctfail_message",
            "An XCTFail call should include a description of the assertion",
        ),
        fatalErrorMessage => (
            "fatal_error_message",
            "A fatalError call should have a message",
        ),
        discouragedAssert => (
            "discouraged_assert",
            "Prefer `assertionFailure()` and/or `preconditionFailure()` over `assert(false)`",
        ),
        nslocalizedstringKey => (
            "nslocalizedstring_key",
            "Static strings should be used as key/comment in NSLocalizedString in order for genstrings to work",
        ),
        nslocalizedstringRequireBundle => (
            "nslocalizedstring_require_bundle",
            "Calls to NSLocalizedString should specify the bundle which contains the strings file",
        ),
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

#[test]
fn attachedStatementHeadsSkipExpressionsUntilTheNextStatement() {
    for head in [
        "return",
        "throw",
        "in",
        "where",
        "case",
        "if",
        "guard",
        "while",
        "fallthrough",
    ] {
        for isMember in [false, true, false] {
            let mut parts = vec![];
            if isMember {
                parts.extend([(word, "v"), (symbol, ".")]);
            }
            parts.push((word, head));
            parts.extend([
                (symbol, "/"),
                (word, "try"),
                (symbol, "!"),
                (whitespace, " "),
                (word, "v"),
                (whitespace, " "),
                (word, "as"),
                (symbol, "!"),
                (whitespace, " "),
                (word, "T"),
                (symbol, "/"),
                (symbol, ";"),
                (whitespace, " "),
                (word, "try"),
                (symbol, "!"),
                (whitespace, " "),
                (word, "x"),
            ]);
            let start = head.len() + if isMember { 2 } else { 0 };
            let last = (start + 16, start + 19);
            if !isMember {
                positions(&parts, forceTry, &[last]);
                positions(&parts, forceCast, &[]);
            } else {
                positions(&parts, forceTry, &[(start + 1, start + 4), last]);
                positions(&parts, forceCast, &[(start + 8, start + 10)]);
            }
        }
    }
}

#[test]
fn recoveryDoesNotBypassNestingOrConditionalLimits() {
    for depth in [1, 12, 1024, 1025, 1024] {
        for (open, close, message) in [
            ("(", ")", "Lint nesting limit"),
            ("#if", "#endif", "Lint condition limit"),
        ] {
            let mut parts = vec![(word, "return"), (symbol, "/")];
            if open == "#if" {
                parts.push((symbol, "("));
            }
            parts.extend(vec![(symbol, open); depth]);
            parts.extend([(word, "try"), (symbol, "!")]);
            parts.extend(vec![(symbol, close); depth]);
            if open == "#if" {
                parts.push((symbol, ")"));
            }
            if depth > 1024 {
                assert_eq!(analyze(&parts, forceTry), Err(message.into()));
            } else {
                positions(&parts, forceTry, &[]);
            }
        }
    }
}

#[test]
fn anUnexpectedParenthesisCannotCloseACollectionOrTheEnclosingBlock() {
    for (middle, expected) in [(")", &[][..]), ("x", &[(10, 12)][..]), (")", &[][..])] {
        let item = if middle == ")" { symbol } else { word };
        let parts = [
            (word, "try"),
            (symbol, "!"),
            (symbol, "/"),
            (symbol, "["),
            (item, middle),
            (symbol, "]"),
            (symbol, "/"),
            (whitespace, " "),
            (word, "as"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "T"),
            (symbol, ";"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
        ];
        positions(&parts, forceCast, expected);
        positions(&parts, forceTry, &[(0, 3), (17, 20)]);
    }
}

#[test]
fn onlyAPostfixSlashImmediatelyAfterACastTypeSkipsTheNextExpression() {
    for marker in ["!", "?", ""] {
        for (before, after, skipped) in [
            ("", "", false),
            ("", " ", true),
            (" ", " ", false),
            ("", "\t", true),
            (" ", "", false),
            ("", "\n", false),
        ] {
            let mut parts = vec![(word, "v"), (whitespace, " "), (word, "as")];
            if !marker.is_empty() {
                parts.push((symbol, marker));
            }
            parts.extend([(whitespace, " "), (word, "T")]);
            if !before.is_empty() {
                parts.push((whitespace, before));
            }
            parts.push((symbol, "/"));
            if !after.is_empty() {
                parts.push((whitespace, after));
            }
            parts.extend([
                (symbol, "("),
                (word, "try"),
                (symbol, "!"),
                (word, "x"),
                (symbol, ")"),
            ]);
            if skipped {
                positions(&parts, forceTry, &[]);
            } else {
                let start = 8 + marker.len() + before.len() + after.len();
                positions(&parts, forceTry, &[(start, start + 3)]);
            }
        }
    }
}

#[test]
fn aClosureSearchChecksTheNestedScopeLimitAndTheOriginalSpans() {
    for depth in [0, 1, 7, 32, 1023, 1024, 1025, 1023, 0] {
        let mut input = vec![
            (word, "let"),
            (whitespace, " "),
            (word, "v"),
            (whitespace, " "),
            (symbol, "="),
            (whitespace, " "),
            (word, "f"),
            (symbol, "("),
            (word, "a"),
            (whitespace, " "),
            (word, "as"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "T"),
            (symbol, "/"),
            (symbol, ","),
            (whitespace, " "),
        ];
        input.extend(vec![(symbol, "["); depth]);
        input.push((word, "b"));
        input.extend(vec![(symbol, "]"); depth]);
        input.extend([
            (symbol, ","),
            (whitespace, " "),
            (symbol, "{"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "b"),
            (whitespace, " "),
            (symbol, "}"),
            (symbol, ")"),
            (symbol, ";"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "c"),
        ]);
        if depth > 1023 {
            for rule in [forceCast, forceTry, fallthrough] {
                assert_eq!(analyze(&input, rule), Err("Lint nesting limit".into()));
            }
        } else {
            let first = 25 + 2 * depth;
            positions(
                &input,
                forceTry,
                &[(first, first + 3), (first + 11, first + 14)],
            );
            positions(&input, forceCast, &[(12, 14)]);
            positions(&input, fallthrough, &[]);
        }
    }
}

#[test]
fn pendingHeadersAreBoundedEvenBeforeTheFirstBrace() {
    for depth in [1, 2, 32, 1023, 1024, 1025, 1024, 1] {
        for header in ["if", "switch"] {
            let mut parts = [(word, header), (whitespace, " ")].repeat(depth);
            parts.extend([(word, "try"), (symbol, "!"), (whitespace, " "), (word, "x")]);
            if depth > 1024 {
                for rule in [forceTry, forceCast, fallthrough] {
                    assert_eq!(analyze(&parts, rule), Err("Lint nesting limit".into()));
                }
            } else {
                let start = depth * if header == "if" { 3 } else { 7 };
                positions(&parts, forceTry, &[(start, start + 3)]);
                positions(&parts, forceCast, &[]);
                positions(&parts, fallthrough, &[]);
            }
        }
    }
    let mut series = [
        (word, "if"),
        (whitespace, " "),
        (word, "x"),
        (symbol, "{"),
        (symbol, "}"),
        (symbol, ";"),
    ]
    .repeat(2048);
    series.extend([(word, "try"), (symbol, "!")]);
    positions(&series, forceTry, &[(14336, 14339)]);
}

#[test]
fn nestedAttributeArgumentsKeepTheirOriginalByteOffsets() {
    for depth in [1, 2, 7, 64, 1024, 4096, 1] {
        let closes = format!("{}&", ">".repeat(depth));
        for spaced in [false, true, false] {
            let mut parts = vec![
                (word, "x"),
                (whitespace, " "),
                (word, "as"),
                (symbol, "!"),
                (whitespace, " "),
                (symbol, "@"),
                (word, "A"),
                (symbol, "<"),
            ];
            parts.extend([(word, "B"), (symbol, "<")].repeat(depth));
            parts.extend([
                (word, "T"),
                (symbol, closes.as_str()),
                (word, "Q"),
                (symbol, ">"),
                (whitespace, " "),
                (symbol, "("),
                (word, "P"),
                (symbol, ")"),
                (whitespace, " "),
                (symbol, "->"),
                (whitespace, " "),
                (word, "R"),
            ]);
            if spaced {
                parts.push((whitespace, " "));
            }
            parts.extend([
                (symbol, "/"),
                (whitespace, " "),
                (symbol, "("),
                (word, "try"),
                (symbol, "!"),
                (whitespace, " "),
                (word, "u"),
                (symbol, "("),
                (symbol, ")"),
                (symbol, ")"),
                (symbol, ";"),
                (whitespace, " "),
                (word, "try"),
                (symbol, "!"),
                (whitespace, " "),
                (word, "z"),
                (symbol, "("),
                (symbol, ")"),
            ]);
            // Each B<T> layer adds three bytes around the inner type.
            let offset = 3 * depth;
            if spaced {
                positions(
                    &parts,
                    forceTry,
                    &[(26 + offset, 29 + offset), (37 + offset, 40 + offset)],
                );
            } else {
                positions(&parts, forceTry, &[(36 + offset, 39 + offset)]);
            }
            positions(&parts, forceCast, &[(2, 4)]);
            positions(&parts, fallthrough, &[]);
        }
    }
}

#[test]
fn fusedAttributeSuffixesKeepTheNextStatementAtItsOriginalOffset() {
    for (closing, expected) in [
        (">?", &[(33, 36)][..]),
        (">", &[(22, 25), (32, 35)][..]),
        (">!", &[(33, 36)][..]),
        (">", &[(22, 25), (32, 35)][..]),
    ] {
        let parts = [
            (word, "let"),
            (whitespace, " "),
            (word, "v"),
            (whitespace, " "),
            (symbol, "="),
            (whitespace, " "),
            (word, "x"),
            (whitespace, " "),
            (word, "as"),
            (symbol, "!"),
            (whitespace, " "),
            (symbol, "@"),
            (word, "A"),
            (symbol, "<"),
            (word, "T"),
            (symbol, closing),
            (whitespace, " "),
            (symbol, "/"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "f"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, ";"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "g"),
            (symbol, "("),
            (symbol, ")"),
            (whitespace, "\n"),
        ];
        positions(&parts, forceTry, expected);
        positions(&parts, forceCast, &[(10, 12)]);
        positions(&parts, fallthrough, &[]);
        positions(&parts, forceTry, expected);
    }
}

#[test]
fn genericAttributeNestingIsBoundedWithinEachSwitchSubject() {
    for depth in [1, 2, 7, 64, 1023, 1024, 1025, 1024, 1] {
        let mut parts = vec![
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "f"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, ";"),
            (whitespace, " "),
            (word, "switch"),
            (whitespace, " "),
            (unknown, "\\"),
            (word, "Box"),
            (symbol, "<"),
        ];
        parts.extend([(symbol, "@"), (word, "A"), (symbol, "<")].repeat(depth));
        parts.push((word, "T"));
        parts.extend([(symbol, ">"), (whitespace, " "), (word, "U")].repeat(depth));
        parts.extend([
            (symbol, ">"),
            (symbol, "."),
            (word, "x"),
            (whitespace, " "),
            (symbol, "{"),
            (symbol, "}"),
            (symbol, ";"),
            (whitespace, " "),
            (word, "try"),
            (symbol, "!"),
            (whitespace, " "),
            (word, "g"),
            (symbol, "("),
            (symbol, ")"),
        ]);
        if depth > 1024 {
            for rule in [forceTry, forceCast, fallthrough] {
                assert_eq!(analyze(&parts, rule), Err("Lint nesting limit".into()));
            }
        } else {
            // Each attribute adds six bytes around its type argument.
            let offset = 6 * depth;
            positions(&parts, forceTry, &[(0, 3), (31 + offset, 34 + offset)]);
            positions(&parts, forceCast, &[]);
            positions(&parts, fallthrough, &[]);
        }
    }
}

#[test]
fn onlyASingleUnknownNonASCIIScalarCanBeSkippedAsTrivia() {
    for (kind, gap, attached) in [
        (unknown, "\u{2003}", true),
        (unknown, "\u{a0}", false),
        (unknown, "\u{feff}", true),
        (unknown, "\u{2003}\u{2003}", false),
        (literal, "\u{2003}", false),
        (word, "\u{2003}", false),
        (word, "\u{301}", false),
        (word, "\u{1dc0}", false),
        (unknown, "\\", false),
        (unknown, "\u{2003}", true),
    ] {
        let tokens = [(word, "try"), (kind, gap), (symbol, "!"), (word, "x")];
        positions(&tokens, forceTry, if attached { &[(0, 3)] } else { &[] });
        positions(&tokens, forceCast, &[]);
        positions(&tokens, fallthrough, &[]);
    }
    positions(
        &[
            (word, "π"),
            (unknown, "\u{a0}"),
            (word, "as"),
            (symbol, "!"),
            (word, "T"),
        ],
        forceCast,
        &[(4, 6)],
    );
}

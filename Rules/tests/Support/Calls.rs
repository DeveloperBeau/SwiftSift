use super::{analyze, positions};
use Entities::{
    DiagnosticRule::{self, *},
    Span, Token,
    TokenKind::*,
};
use Rules::Rules;

const CallRules: [DiagnosticRule; 7] = [
    legacyRandom,
    legacyUigraphicsFunction,
    xctfailMessage,
    fatalErrorMessage,
    discouragedAssert,
    nslocalizedstringKey,
    nslocalizedstringRequireBundle,
];

#[test]
fn eachRuleReportsOnlyItsOwnBytesInAMixedSequence() {
    let parts = [
        (word, "π"),
        (symbol, ";"),
        (word, "drand48"),
        (symbol, "("),
        (symbol, ")"),
        (symbol, ";"),
        (word, "UIGraphicsEndImageContext"),
        (symbol, "("),
        (symbol, ")"),
        (symbol, ";"),
        (word, "XCTFail"),
        (symbol, "("),
        (symbol, ")"),
        (symbol, ";"),
        (word, "fatalError"),
        (symbol, "("),
        (symbol, ")"),
        (symbol, ";"),
        (word, "assert"),
        (symbol, "("),
        (word, "false"),
        (symbol, ")"),
        (symbol, ";"),
        (word, "NSLocalizedString"),
        (symbol, "("),
        (word, "💡"),
        (symbol, ","),
        (word, "comment"),
        (symbol, ":"),
        (word, "note"),
        (symbol, ")"),
    ];
    for (rule, start, end) in [
        (legacyRandom, 3, 10),
        (legacyUigraphicsFunction, 13, 38),
        (xctfailMessage, 41, 48),
        (fatalErrorMessage, 51, 61),
        (discouragedAssert, 64, 70),
        (nslocalizedstringRequireBundle, 78, 95),
        (legacyRandom, 3, 10),
    ] {
        positions(&parts, rule, &[(start, end)]);
        positions(&[], rule, &[]);
    }
    positions(&parts, nslocalizedstringKey, &[(96, 100), (109, 113)]);
    for rule in CallRules {
        positions(
            &[(stringSegment, "drand48(); XCTFail(); assert(false)")],
            rule,
            &[],
        );
    }
}

#[test]
fn observingANameDoesNotImplyAnInvocation() {
    for (name, rule, end) in [
        ("drand48", legacyRandom, 7),
        ("UIGraphicsEndImageContext", legacyUigraphicsFunction, 25),
        ("XCTFail", xctfailMessage, 7),
        ("fatalError", fatalErrorMessage, 10),
        ("NSLocalizedString", nslocalizedstringRequireBundle, 17),
    ] {
        for (kind, open, reports) in [
            (word, symbol, true),
            (stringSegment, symbol, false),
            (comment, symbol, false),
            (word, literal, false),
            (word, symbol, true),
        ] {
            let tokens = [(kind, name), (open, "("), (symbol, ")")];
            let span = [(0, end)];
            positions(&tokens, rule, if reports { &span } else { &[] });
        }
        positions(&[(word, name)], rule, &[]);
        positions(
            &[
                (word, name),
                (whitespace, "\n"),
                (symbol, "("),
                (symbol, ")"),
            ],
            rule,
            &[],
        );
        positions(
            &[
                (word, name),
                (symbol, "("),
                (word, "_"),
                (symbol, ":"),
                (symbol, ")"),
            ],
            rule,
            &[],
        );
    }
    for (kind, reports) in [
        (word, true),
        (literal, false),
        (stringSegment, false),
        (word, true),
    ] {
        let parts = [
            (word, "assert"),
            (symbol, "("),
            (kind, "false"),
            (symbol, ")"),
        ];
        positions(
            &parts,
            discouragedAssert,
            if reports { &[(0, 6)] } else { &[] },
        );
    }
}

#[test]
fn sourceValidationCannotLeakEarlierCallFindings() {
    let input = "drand48()x";
    let token = |kind, start, end| Token {
        kind,
        span: Span::new(input, start, end).unwrap(),
    };
    let prefix = [token(word, 0, 7), token(symbol, 7, 8), token(symbol, 8, 9)];
    for rule in CallRules {
        assert_eq!(
            Rules.diagnosticAnalysis(input, &prefix, rule),
            Err("Incomplete token stream".into())
        );
        for tail in [
            token(word, 8, 10),
            token(whitespace, 9, 10),
            token(word, 9, 9),
        ] {
            assert_eq!(
                Rules.diagnosticAnalysis(input, &[prefix[0], prefix[1], prefix[2], tail], rule),
                Err("Invalid token stream".into())
            );
        }
        let other = Token {
            kind: word,
            span: Span::new("ab", 0, 1).unwrap(),
        };
        assert_eq!(
            Rules.diagnosticAnalysis("π", &[other], rule),
            Err("Invalid token range".into())
        );
        for (piece, error) in [
            (
                (comment, "// swiftlint:disable all"),
                "Unsupported rule directive in a comment",
            ),
            ((unknown, "\0"), "Unsupported source control character"),
            ((unknown, "\u{b}"), "Unsupported source control character"),
            ((unknown, "\u{c}"), "Unsupported source control character"),
        ] {
            let values = [(word, "drand48"), (symbol, "("), (symbol, ")"), piece];
            assert_eq!(analyze(&values, rule), Err(error.into()));
        }
        positions(&[(comment, "// swiftformat:disable all")], rule, &[]);
        positions(
            &[(word, "drand48"), (symbol, "("), (symbol, ")")],
            legacyRandom,
            &[(0, 7)],
        );
    }
}

#[test]
fn repeatedNestedInvocationsRemainOrderedAndHaveABoundedStack() {
    for depth in [1, 2, 9, 1024, 1025, 3, 1024] {
        let mut parts = [(word, "drand48"), (symbol, "(")].repeat(depth);
        parts.extend(vec![(symbol, ")"); depth]);
        if depth > 1024 {
            assert_eq!(
                analyze(&parts, legacyRandom),
                Err("Lint nesting limit".into())
            );
        } else {
            let expected = (0..depth).map(|i| (8 * i, 8 * i + 7)).collect::<Vec<_>>();
            positions(&parts, legacyRandom, &expected);
            positions(&parts, legacyUigraphicsFunction, &[]);
        }
    }
}

#[test]
fn oneExtraCallFailsTheWholeReportAndTheNextSourceIsClean() {
    for count in [1, 65_536, 65_537, 0, 2] {
        let parts = [
            (word, "drand48"),
            (symbol, "("),
            (symbol, ")"),
            (whitespace, "\n"),
        ]
        .repeat(count);
        let result = analyze(&parts, legacyRandom);
        if count > 65_536 {
            assert_eq!(result, Err("Too many lint findings".into()));
        } else {
            assert!(result.is_ok());
            let result = result.unwrap();
            assert!(result.edits.is_empty());
            assert_eq!(result.findings.len(), count);
            for (index, item) in result.findings.iter().enumerate() {
                assert_eq!(
                    (item.span.start(), item.span.end()),
                    (10 * index, 10 * index + 7)
                );
                assert_eq!(item.ruleID, "legacy_random");
            }
        }
    }
}

#[test]
fn anUnfinishedArgumentListCannotHideItsLastValueOrDuplicateACall() {
    let localized = [
        (word, "NSLocalizedString"),
        (symbol, "("),
        (word, "key"),
        (symbol, ","),
        (word, "comment"),
        (symbol, ":"),
        (word, "note"),
    ];
    for ending in [false, true, false] {
        let mut source = localized.to_vec();
        if ending {
            source.push((symbol, ")"));
        }
        positions(&source, nslocalizedstringKey, &[(18, 21), (30, 34)]);
        positions(&source, nslocalizedstringRequireBundle, &[(0, 17)]);
        source.extend([(whitespace, "\n"), (word, "XCTFail"), (symbol, "(")]);
        positions(
            &source,
            xctfailMessage,
            &[(if ending { 36 } else { 35 }, if ending { 43 } else { 42 })],
        );
    }
}

#[test]
fn nestedGenericCommasStayOutOfTheArgumentListUpToTheDepthLimit() {
    for grouped in [false, true] {
        for depth in [1, 2, 7, 1024, 1025, 1024, 1] {
            let mut parts = vec![
                (word, "NSLocalizedString"),
                (symbol, "("),
                (word, "key"),
                (symbol, ":"),
            ];
            if grouped {
                parts.extend([(word, "A"), (symbol, "<"), (symbol, "(")]);
            }
            parts.extend([(word, "X"), (symbol, "<")].repeat(depth - usize::from(grouped)));
            parts.push((word, "T"));
            if grouped {
                parts.extend(vec![(symbol, ">"); depth - 1]);
                parts.push((symbol, ")"));
            }
            parts.extend([(symbol, ","), (word, "V")]);
            parts.extend(vec![(symbol, ">"); if grouped { 1 } else { depth }]);
            parts.extend([
                (symbol, "."),
                (word, "x"),
                (symbol, ","),
                (word, "k"),
                (symbol, ")"),
            ]);
            if depth > 1024 {
                assert_eq!(
                    analyze(&parts, nslocalizedstringKey),
                    Err("Lint nesting limit".into())
                );
            } else {
                // The prefix before the repeated type is 22 bytes. Each layer
                // adds a name, an opening angle and a closing angle.
                let offset = 28 + 3 * depth + if grouped { 2 } else { 0 };
                positions(&parts, nslocalizedstringKey, &[(offset, offset + 1)]);
                positions(&parts, nslocalizedstringRequireBundle, &[(0, 17)]);
            }
        }
    }
}

#[test]
fn closedOrAbandonedTypeArgumentsReleaseTheirStorageForTheNextCall() {
    for invalid in [true, false, true] {
        let mut one = vec![
            (word, "NSLocalizedString"),
            (symbol, "("),
            (word, "key"),
            (symbol, ":"),
            (word, "A"),
            (symbol, "<"),
            (word, "X"),
            (symbol, ","),
            (word, "V"),
        ];
        if !invalid {
            one.extend([(symbol, ">"), (symbol, "."), (word, "k")]);
        }
        one.extend([(symbol, ")"), (whitespace, "\n")]);
        let parts = one.repeat(1026);
        let expected = if invalid {
            (0..1026)
                .map(|i| (29 * i + 26, 29 * i + 27))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        positions(&parts, nslocalizedstringKey, &expected);
    }
}

#[test]
fn interleavedStaticAndDynamicValuesRespectTheNearestCall() {
    for repeat in [1, 2, 17, 128, 1] {
        let mut parts = Vec::new();
        let mut dynamic = Vec::new();
        let mut missing = Vec::new();
        let mut offset = 0;
        for index in 0..repeat {
            parts.extend([(word, "NSLocalizedString"), (symbol, "(")]);
            if index % 2 == 0 {
                parts.extend([
                    (word, "k"),
                    (symbol, ","),
                    (word, "comment"),
                    (symbol, ":"),
                    (word, "c"),
                ]);
                dynamic.extend([(offset + 18, offset + 19), (offset + 28, offset + 29)]);
                missing.push((offset, offset + 17));
                offset += 31;
            } else {
                parts.extend([
                    (stringDelimiter, "\""),
                    (stringSegment, "k"),
                    (stringDelimiter, "\""),
                    (symbol, ","),
                    (word, "bundle"),
                    (symbol, ":"),
                    (word, "b"),
                ]);
                offset += 32;
            }
            parts.extend([(symbol, ")"), (whitespace, "\n")]);
        }
        positions(&parts, nslocalizedstringKey, &dynamic);
        positions(&parts, nslocalizedstringRequireBundle, &missing);
    }
}

#[test]
fn selectorRangesBeginWithTheModuleAndEndWithTheName() {
    let direct = [
        (word, "π"),
        (comment, "/*:*/"),
        (symbol, ":"),
        (symbol, ":"),
        (whitespace, " "),
        (word, "drand48"),
        (symbol, "("),
        (symbol, ")"),
    ];
    positions(&direct, legacyRandom, &[(0, 17)]);
    positions(&direct, fatalErrorMessage, &[]);
    let mut broken = direct;
    broken[3].0 = literal;
    positions(&broken, legacyRandom, &[]);
    // A completed literal releases a separate call on the next line.
    broken[4] = (whitespace, "\n");
    positions(&broken, legacyRandom, &[(10, 17)]);
    broken[3].0 = symbol;
    positions(&broken, legacyRandom, &[(10, 17)]);
    broken[1] = (comment, "/*\n*/");
    broken[4] = (whitespace, " ");
    positions(&broken, legacyRandom, &[(0, 17)]);
    broken = direct;
    broken[5].0 = stringSegment;
    positions(&broken, legacyRandom, &[]);
    broken = direct;
    broken[0].0 = literal;
    positions(&broken, legacyRandom, &[]);
    let mut split = Vec::from(direct);
    split.insert(3, (comment, "/**/"));
    positions(&split, legacyRandom, &[]);
    positions(&direct, legacyRandom, &[(0, 17)]);
    positions(
        &[(word, "M"), (symbol, ":"), (symbol, ":")],
        legacyRandom,
        &[],
    );
    positions(
        &[
            (word, "M"),
            (symbol, ":"),
            (word, "drand48"),
            (symbol, "("),
            (symbol, ")"),
        ],
        legacyRandom,
        &[],
    );
}

#[test]
fn aNestedAccessorPrefixVisitsOnlyItsOwnAttributeList() {
    for depth in [1, 2, 16, 64, 16, 2, 1] {
        let mut tokens = Vec::new();
        for _ in 0..depth {
            tokens.extend([
                (word, "drand48"),
                (symbol, "{"),
                (symbol, "@"),
                (word, "A"),
                (symbol, "("),
            ]);
        }
        tokens.extend([(word, "drand48"), (symbol, "("), (symbol, ")")]);
        for _ in 0..depth {
            tokens.extend([
                (symbol, ")"),
                (whitespace, " "),
                (word, "init"),
                (symbol, "{"),
                (symbol, "}"),
                (symbol, "}"),
            ]);
        }
        positions(&tokens, legacyRandom, &[(depth * 11, depth * 11 + 7)]);
    }
}

#[test]
fn recoveredPathOperandsRespectTheRemainingScopeLimit() {
    for outer in [0, 1, 7, 64] {
        for depth in [1, 1024 - outer, 1025 - outer, 2] {
            let mut parts = vec![(symbol, "{"); outer];
            parts.extend([
                (word, "if"),
                (whitespace, " "),
                (unknown, "\\"),
                (word, "T"),
                (symbol, "."),
                (word, "x"),
                (whitespace, " "),
                (symbol, "??"),
                (whitespace, " "),
                (word, "f"),
            ]);
            parts.extend(vec![(symbol, "("); depth]);
            parts.extend(vec![(symbol, ")"); depth]);
            parts.extend([
                (whitespace, " "),
                (symbol, "{"),
                (word, "drand48"),
                (symbol, "("),
                (symbol, ")"),
                (symbol, "}"),
            ]);
            parts.extend(vec![(symbol, "}"); outer]);
            if depth + outer > 1024 {
                assert_eq!(
                    analyze(&parts, legacyRandom),
                    Err("Lint nesting limit".into())
                );
            } else {
                let start = outer + 14 + depth * 2;
                positions(&parts, legacyRandom, &[(start, start + 7)]);
            }
        }
    }
}

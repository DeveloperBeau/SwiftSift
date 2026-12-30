//! Source coordinates and rejection across independently annotated token streams.
mod Support;

use Entities::{Span, Statement, TokenKind::*};
use Support::parse;

#[test]
fn unicodeTriviaAndLineEndingsPreserveEachOriginalRange() {
    let source = "\u{feff}/* π */\r\nimport Café // 水\r\nlet 💡\t=  #\"a=b\"#\rvar end=42";
    let statements = parse(&[
        (unknown, "\u{feff}"),
        (comment, "/* π */"),
        (whitespace, "\r\n"),
        (word, "import"),
        (whitespace, " "),
        (word, "Café"),
        (whitespace, " "),
        (comment, "// 水"),
        (whitespace, "\r\n"),
        (word, "let"),
        (whitespace, " "),
        (word, "💡"),
        (whitespace, "\t"),
        (symbol, "="),
        (whitespace, "  "),
        (literal, "#\"a=b\"#"),
        (whitespace, "\r"),
        (word, "var"),
        (whitespace, " "),
        (word, "end"),
        (symbol, "="),
        (literal, "42"),
    ])
    .unwrap();
    let [
        Statement::plainImport { module },
        Statement::binding { separator: first },
        Statement::binding { separator: last },
    ] = statements.as_slice()
    else {
        panic!("expected an import and two bindings")
    };
    assert_eq!((module.start(), module.end()), (20, 25));
    assert_eq!(module.text(source), Some("Café"));
    assert_eq!((first.span().start(), first.span().end()), (42, 46));
    assert_eq!(first.span().text(source), Some("\t=  "));
    assert_eq!((last.span().start(), last.span().end()), (61, 62));
    assert_eq!(last.span().text(source), Some("="));
}

#[test]
fn oneBoundaryHidesEveryNestedConditionalDeclaration() {
    let source =
        "import X\n#if A\nimport X\n#if B\nlet a=1\n#endif\n#else\nimport X\n#endif\nimport X";
    let import = [(word, "import"), (whitespace, " "), (word, "X")];
    let start = [
        (whitespace, "\n"),
        (symbol, "#if"),
        (whitespace, " "),
        (word, "A"),
        (whitespace, "\n"),
    ];
    let end = [(whitespace, "\n"), (symbol, "#endif"), (whitespace, "\n")];
    let body = [
        &import[..],
        &start,
        &import,
        &[
            (whitespace, "\n"),
            (symbol, "#if"),
            (whitespace, " "),
            (word, "B"),
            (whitespace, "\n"),
            (word, "let"),
            (whitespace, " "),
            (word, "a"),
            (symbol, "="),
            (literal, "1"),
        ],
        &end,
        &[(symbol, "#else"), (whitespace, "\n")],
        &import,
        &end,
        &import,
    ]
    .concat();
    assert_eq!(
        parse(&body).unwrap(),
        [
            Statement::plainImport {
                module: Span::new(source, 7, 8).unwrap()
            },
            Statement::boundary,
            Statement::plainImport {
                module: Span::new(source, 74, 75).unwrap()
            }
        ]
    );
}

#[test]
fn malformedSuffixCannotExposeEarlierDeclarations() {
    let head = [
        (word, "let"),
        (comment, "/*gap*/"),
        (word, "k"),
        (symbol, "="),
        (literal, "1"),
        (comment, "/*\r*/"),
    ];
    let valid = [
        &head[..],
        &[(word, "import"), (whitespace, " "), (word, "OK")],
    ]
    .concat();
    for tail in [
        vec![(word, "import")],
        vec![(unknown, "$")],
        vec![(symbol, "/"), (word, "regex"), (symbol, "/")],
        vec![
            (symbol, "#if"),
            (whitespace, " "),
            (word, "DEBUG"),
            (whitespace, "\n"),
            (word, "let"),
            (whitespace, "\n"),
            (symbol, "#endif"),
        ],
        vec![
            (word, "var"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "=="),
            (literal, "0"),
        ],
    ] {
        assert!(parse(&[&head[..], &tail].concat()).is_err());
        assert_eq!(parse(&valid).unwrap().len(), 2);
    }
}

#[test]
fn generatedGapsAndNestedRegionsHaveBoundedIndependentResults() {
    for depth in [1, 2, 7, 128, 255, 256, 4096] {
        let mut region = vec![];
        for _ in 0..depth {
            region.extend([
                (symbol, "#if"),
                (whitespace, " "),
                (word, "A"),
                (whitespace, "\n"),
            ]);
        }
        region.extend([
            (word, "let"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "="),
            (literal, "1"),
            (whitespace, "\n"),
        ]);
        for _ in 0..depth {
            region.extend([(symbol, "#endif"), (whitespace, "\n")]);
        }
        if depth > 255 {
            assert_eq!(
                parse(&region).unwrap_err(),
                "Conditional nesting limit at byte 1530"
            );
            continue;
        }
        assert_eq!(parse(&region).unwrap(), [Statement::boundary]);
        region.truncate(region.len() - 2);
        assert_eq!(parse(&region).unwrap_err(), "Missing #endif");
    }
    for before in 0..=12 {
        for after in 0..=12 {
            let left = "\t".repeat(before);
            let right = " ".repeat(after);
            let mut pieces = vec![(word, "var"), (whitespace, " "), (word, "k")];
            if before > 0 {
                pieces.push((whitespace, &left));
            }
            pieces.push((symbol, "="));
            if after > 0 {
                pieces.push((whitespace, &right));
            }
            pieces.push((literal, "9"));
            let result = parse(&pieces);
            if (before == 0) != (after == 0) {
                assert!(result.is_err());
            } else {
                let actual = result.unwrap();
                let [Statement::binding { separator }] = actual.as_slice() else {
                    panic!("expected one binding")
                };
                assert_eq!(
                    (separator.span().start(), separator.span().end()),
                    (5, 6 + before + after)
                );
            }
        }
    }
}

#[test]
fn generatedKindsAndRangeBreaksCannotProducePartialResults() {
    use Entities::{Token, TokenKind};
    use Parser::Parser;
    let source = "let x=1\r\nimport Tea";
    let parts = [
        (word, 0, 3),
        (whitespace, 3, 4),
        (word, 4, 5),
        (symbol, 5, 6),
        (literal, 6, 7),
        (whitespace, 7, 9),
        (word, 9, 15),
        (whitespace, 15, 16),
        (word, 16, 19),
    ];
    let tokens = parts.map(|(kind, start, end)| Token {
        kind,
        span: Span::new(source, start, end).unwrap(),
    });
    for i in 0..tokens.len() {
        for kind in [TokenKind::unknown, TokenKind::comment] {
            let mut altered = tokens;
            altered[i].kind = kind;
            assert!(
                Parser.statements(source, &altered).is_err(),
                "index {i} kind {kind:?}"
            );
        }
        for end in 0..=source.len() {
            let mut altered = tokens;
            altered[i].span = Span::new(source, 0, end).unwrap();
            if i == 0 && end == 3 {
                assert_eq!(Parser.statements(source, &altered).unwrap().len(), 2);
            } else {
                assert!(
                    Parser.statements(source, &altered).is_err(),
                    "index {i} end {end}"
                );
            }
        }
    }
}

#[test]
fn malformedWholeLinesAreReportedAtTheirFirstByte() {
    let parts = [
        (comment, "// 🌿"),
        (whitespace, "\r\n\t"),
        (word, "let"),
        (whitespace, " "),
        (word, "x"),
        (symbol, "="),
    ];
    assert_eq!(
        parse(&parts).unwrap_err(),
        "Unsupported or malformed statement at byte 10"
    );
    assert_eq!(
        parse(&[
            (word, "let"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "="),
            (literal, "1"),
            (symbol, "+")
        ])
        .unwrap_err(),
        "Unsupported token at byte 7"
    );
}

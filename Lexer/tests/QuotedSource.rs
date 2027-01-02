//! Quoted text and interpolation boundaries with original UTF-8 offsets.
use Entities::TokenKind::*;
use Entities::{SyntaxFailure, Token, TokenKind};
use Lexer::Lexer;

fn expect(source: &str, parts: &[(TokenKind, &str)]) {
    let result = Lexer.scanForRules(source);
    assert!(result.is_ok(), "{source:?}: {result:?}");
    let tokens = result.unwrap();
    assert_eq!(Token::validate(source, &tokens), Ok(()), "{source:?}");
    let actual: Vec<_> = tokens
        .iter()
        .map(|t| (t.kind, t.span.text(source).unwrap()))
        .collect();
    assert_eq!(actual, parts, "{source:?}");
}

fn reject(source: &str, offset: usize, reason: &str) {
    assert_eq!(
        Lexer.scanForRules(source),
        Err(SyntaxFailure {
            offset,
            reason: format!("{reason} at byte {offset}")
        }),
        "{source:?}"
    );
}

#[test]
fn rawNamesKeepOperatorsCommentsAndKeywordsInsideOneWord() {
    for name in [
        "self",
        "π",
        "a b",
        "1.2",
        "a/*x*/",
        "a//z",
        "a)b",
        "🌏",
        "a/b",
        "a*b",
        "a#\"b",
        " a ",
        "á",
        "swiftlint:disable",
        "@",
    ] {
        let quoted = format!("`{name}`");
        let source = format!("{quoted}!");
        expect(&source, &[(word, &quoted), (symbol, "!")]);
        assert_eq!(
            Lexer.tokens(&source),
            Err("Unsupported backtick identifier at byte 0".into())
        );
    }
    for invalid in [
        "",
        "   ",
        "+",
        "/*",
        "*/",
        ".",
        "...",
        "÷",
        "a\\b",
        "a\tb",
        "a\u{a0}b",
        "a\u{2028}b",
        "a\u{7f}",
        "a\0b",
    ] {
        reject(&format!("π `{invalid}`"), 3, "Invalid backtick identifier");
        expect("`ok`", &[(word, "`ok`")]);
    }
    for end in ["", "\n`", "\r`", "\r\n`"] {
        reject(
            &format!("π `broken{end}"),
            3,
            "Unterminated backtick identifier",
        );
    }
}

#[test]
fn nestedExpressionsKeepTheirOwnCodeAndQuotedBoundaries() {
    expect("\"\"", &[(stringDelimiter, "\""), (stringDelimiter, "\"")]);
    expect(
        "\"π \\(f(\"\\(`a)b`)\", /* ) */ 2.5)) 🦀\"",
        &[
            (stringDelimiter, "\""),
            (stringSegment, "π "),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (word, "f"),
            (symbol, "("),
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (word, "`a)b`"),
            (symbol, ")"),
            (stringDelimiter, "\""),
            (symbol, ","),
            (whitespace, " "),
            (comment, "/* ) */"),
            (whitespace, " "),
            (literal, "2.5"),
            (symbol, ")"),
            (symbol, ")"),
            (stringSegment, " 🦀"),
            (stringDelimiter, "\""),
        ],
    );
    expect(
        "##\"\\(one)\\#(two)\\##(array[1])\"##",
        &[
            (stringDelimiter, "##"),
            (stringDelimiter, "\""),
            (stringSegment, "\\(one)\\#(two)"),
            (stringDelimiter, "\\"),
            (stringDelimiter, "##"),
            (symbol, "("),
            (word, "array"),
            (symbol, "["),
            (literal, "1"),
            (symbol, "]"),
            (symbol, ")"),
            (stringDelimiter, "\""),
            (stringDelimiter, "##"),
        ],
    );
    expect(
        "\"\\(\"\"\"\na\n\"\"\")\"",
        &[
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringSegment, "a"),
            (stringLayout, "\n"),
            (stringDelimiter, "\"\"\""),
            (symbol, ")"),
            (stringDelimiter, "\""),
        ],
    );
    expect(
        "\"\\(items.map {$0/2})\"!?",
        &[
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (word, "items"),
            (symbol, "."),
            (word, "map"),
            (whitespace, " "),
            (symbol, "{"),
            (word, "$0"),
            (symbol, "/"),
            (literal, "2"),
            (symbol, "}"),
            (symbol, ")"),
            (stringDelimiter, "\""),
            (symbol, "!"),
            (symbol, "?"),
        ],
    );
    expect(
        "@_originallyDefinedIn(module:\"M\",iOS 13.0)",
        &[
            (symbol, "@"),
            (word, "_originallyDefinedIn"),
            (symbol, "("),
            (word, "module"),
            (symbol, ":"),
            (stringDelimiter, "\""),
            (stringSegment, "M"),
            (stringDelimiter, "\""),
            (symbol, ","),
            (word, "iOS"),
            (whitespace, " "),
            (literal, "13"),
            (symbol, "."),
            (literal, "0"),
            (symbol, ")"),
        ],
    );
}

#[test]
fn physicalAndEscapedNewlinesEndSegmentsAtTheOriginalBytes() {
    expect(
        "\"a\\nb\\r\\u{a}x\\u{000D}\\\\n\\t\\0\\\"\\u{1f410}\"",
        &[
            (stringDelimiter, "\""),
            (stringSegment, "a\\n"),
            (stringSegment, "b\\r"),
            (stringSegment, "\\u{a}"),
            (stringSegment, "x\\u{000D}"),
            (stringSegment, "\\\\n\\t\\0\\\"\\u{1f410}"),
            (stringDelimiter, "\""),
        ],
    );
    expect(
        "#\"left\\n\\#n\\#u{D}π\"#",
        &[
            (stringDelimiter, "#"),
            (stringDelimiter, "\""),
            (stringSegment, "left\\n\\#n"),
            (stringSegment, "\\#u{D}"),
            (stringSegment, "π"),
            (stringDelimiter, "\""),
            (stringDelimiter, "#"),
        ],
    );
    expect(
        "\"\"\"\n\ta\r\n\t b\r\n\tc\n\t\"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringLayout, "\t"),
            (stringSegment, "a\r\n"),
            (stringLayout, "\t"),
            (stringSegment, " b\r\n"),
            (stringLayout, "\t"),
            (stringSegment, "c"),
            (stringLayout, "\n\t"),
            (stringDelimiter, "\"\"\""),
        ],
    );
    expect(
        "\"\"\"\r\n  \"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\r\n  "),
            (stringDelimiter, "\"\"\""),
        ],
    );
    expect(
        "\"\"\"\n\n\n\"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringSegment, "\n"),
            (stringLayout, "\n"),
            (stringDelimiter, "\"\"\""),
        ],
    );
    expect(
        "\"\"\"\n  a\\nb\n     \n  c\n  \"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringLayout, "  "),
            (stringSegment, "a\\n"),
            (stringSegment, "b\n"),
            (stringLayout, "  "),
            (stringSegment, "   \n"),
            (stringLayout, "  "),
            (stringSegment, "c"),
            (stringLayout, "\n  "),
            (stringDelimiter, "\"\"\""),
        ],
    );
}

#[test]
fn continuationsAndFramingStaySeparateFromLiteralText() {
    expect(
        "#\"\"\"\r\n  a\\#  \t\r\n   b\\\r  \\#(1 // )\n  )\n  \"\"\"#",
        &[
            (stringDelimiter, "#"),
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\r\n"),
            (stringLayout, "  "),
            (stringSegment, "a"),
            (stringLayout, "\\#  \t\r\n"),
            (stringLayout, "  "),
            (stringSegment, " b\\\r"),
            (stringLayout, "  "),
            (stringDelimiter, "\\"),
            (stringDelimiter, "#"),
            (symbol, "("),
            (literal, "1"),
            (whitespace, " "),
            (comment, "// )"),
            (whitespace, "\n  "),
            (symbol, ")"),
            (stringLayout, "\n  "),
            (stringDelimiter, "\"\"\""),
            (stringDelimiter, "#"),
        ],
    );
    expect(
        "\"\"\"\n  \\\n  \\\r  ⛵️\n  \"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringLayout, "  "),
            (stringLayout, "\\\n"),
            (stringLayout, "  "),
            (stringLayout, "\\\r"),
            (stringLayout, "  "),
            (stringSegment, "⛵️"),
            (stringLayout, "\n  "),
            (stringDelimiter, "\"\"\""),
        ],
    );
    expect(
        "\"\"\"\n  a\n  \n  \"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringLayout, "  "),
            (stringSegment, "a\n"),
            (stringLayout, "  "),
            (stringLayout, "\n  "),
            (stringDelimiter, "\"\"\""),
        ],
    );
    expect(
        "\"\"\"\n  \\(a +\n   b)\n  last\n  \"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringLayout, "  "),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (word, "a"),
            (whitespace, " "),
            (symbol, "+"),
            (whitespace, "\n   "),
            (word, "b"),
            (symbol, ")"),
            (stringSegment, "\n"),
            (stringLayout, "  "),
            (stringSegment, "last"),
            (stringLayout, "\n  "),
            (stringDelimiter, "\"\"\""),
        ],
    );
}

#[test]
fn incompleteStringsAndMismatchedInterpolationsReportTheirOriginalOffsets() {
    for (fragment, offset, reason) in [
        ("\"open", 0, "Unterminated string"),
        ("##\"open\"#", 0, "Unterminated string"),
        ("#\"a\"##", 0, "Excess closing hashes"),
        ("\"\\x\"", 0, "Invalid string escape"),
        ("#\"\\##n\"#", 0, "Invalid string escape"),
        ("\"\\u{12_3}\"", 0, "Invalid Unicode escape"),
        ("\"\\u{D800}\"", 0, "Invalid Unicode escape"),
        ("\"\\u{110000}\"", 0, "Invalid Unicode escape"),
        ("\"\\u{000000041}\"", 0, "Invalid Unicode escape"),
        ("\"\\u{}\"", 0, "Invalid Unicode escape"),
        ("\"hi\nbye\"", 0, "Line break in string"),
        ("\"hi\\\nbye\"", 0, "Unsupported line continuation"),
        ("\"hi\tbye\"", 3, "Invalid string control character"),
        ("\"💡\u{0007}\"", 5, "Invalid string control character"),
        ("\"\"\"inline\"\"\"", 0, "Invalid multiline opening"),
        ("\"\"\"\nabc\"\"\"", 0, "Invalid multiline closing"),
        (
            "\"\"\"\nabc\\\n\"\"\"",
            0,
            "Continuation before closing delimiter",
        ),
        (
            "\"\"\"\n  a\n b\n  \"\"\"",
            8,
            "Invalid multiline indentation",
        ),
        (
            "\"\"\"\n  a\n \n  \"\"\"",
            8,
            "Invalid multiline indentation",
        ),
        ("\"\"\"\n\ta\n \"\"\"", 4, "Invalid multiline indentation"),
        ("\"\\(x", 2, "Unterminated interpolation"),
        ("\"\\([1)\"", 5, "Mismatched interpolation delimiter"),
        ("\"\\(})\"", 3, "Mismatched interpolation delimiter"),
        ("\"\\(x\n)\"", 4, "Line break in interpolation"),
        ("\"\\(x //\n)\"", 7, "Line break in interpolation"),
        ("\"\\(x\r)\"", 4, "Line break in interpolation"),
        ("\"\\(x /* )", 5, "Unterminated block comment"),
        ("\"\\(x + \"foo", 7, "Unterminated string"),
        ("\"\\(/(abc))\"", 3, "Ambiguous interpolation slash"),
        ("\"\\(x /y)\"", 5, "Ambiguous interpolation slash"),
        ("\"\\(`a)\"", 3, "Unterminated backtick identifier"),
        ("\"\\(f([x}))\"", 7, "Mismatched interpolation delimiter"),
    ] {
        reject(fragment, offset, reason);
        expect("\"\"", &[(stringDelimiter, "\""), (stringDelimiter, "\"")]);
        reject(&format!("💡\r\n{fragment}"), offset + 6, reason);
    }
}

#[test]
fn interpolationAndExpressionNestingStopAtIndependentLimits() {
    for count in [1, 2, 16, 31, 32, 33, 128, 4096] {
        let source = format!("{}x{}", "\"\\(".repeat(count), ")\"".repeat(count));
        if count > 32 {
            reject(&source, 96, "Interpolation nesting limit");
        } else {
            let tokens = Lexer.scanForRules(&source);
            assert!(tokens.is_ok(), "{count} {tokens:?}");
            let tokens = tokens.unwrap();
            assert_eq!(tokens.len(), count * 5 + 1);
            assert_eq!(Token::validate(&source, &tokens), Ok(()));
            assert_eq!(tokens[count * 3].span.text(&source), Some("x"));
            assert_eq!(tokens[count * 3].kind, word);
        }
    }
    for (opening, closing) in [("(", ")"), ("[", "]"), ("{", "}")] {
        for count in [0, 1, 512, 1023, 1024, 1025, 4096] {
            let source = format!(
                "\"\\({}x{})\"",
                opening.repeat(count),
                closing.repeat(count)
            );
            if count > 1024 {
                reject(&source, 1027, "Interpolation delimiter limit");
            } else {
                let tokens = Lexer.scanForRules(&source);
                assert!(tokens.is_ok(), "{count} {tokens:?}");
                let tokens = tokens.unwrap();
                assert_eq!(tokens.len(), count * 2 + 6);
                assert_eq!(Token::validate(&source, &tokens), Ok(()));
            }
        }
    }
}

#[test]
fn generatedHashCountsKeepOnlyMatchingInterpolationEscapesActive() {
    for width in (1..=32).chain([127, 256, 4096]) {
        let hashes = "#".repeat(width);
        let shorter = "#".repeat(width - 1);
        let text = format!("\\{shorter}(💡)");
        let source = format!("{hashes}\"{text}\\{hashes}(ok)\"{hashes}");
        expect(
            &source,
            &[
                (stringDelimiter, &hashes),
                (stringDelimiter, "\""),
                (stringSegment, &text),
                (stringDelimiter, "\\"),
                (stringDelimiter, &hashes),
                (symbol, "("),
                (word, "ok"),
                (symbol, ")"),
                (stringDelimiter, "\""),
                (stringDelimiter, &hashes),
            ],
        );
        reject(&source[..source.len() - 1], 0, "Unterminated string");
        reject(&format!("{source}#"), 0, "Excess closing hashes");
        assert_eq!(
            Lexer.tokens(&source),
            Err("Unsupported interpolation at byte 0".into())
        );
    }
}

#[test]
fn generatedMultilinePrefixesKeepExcessSpacesAndPhysicalBreaksInContent() {
    for count in [0, 1, 2, 7, 16, 256, 4096] {
        for pad in [" ", "\t"] {
            let prefix = pad.repeat(count);
            for ending in ["\r", "\n", "\r\n"] {
                let source =
                    format!("\"\"\"{ending}{prefix}π{ending}{prefix} 💡{ending}{prefix}\"\"\"");
                let line = format!("π{ending}");
                let finalLayout = format!("{ending}{prefix}");
                let mut expected = vec![(stringDelimiter, "\"\"\""), (stringLayout, ending)];
                if count > 0 {
                    expected.push((stringLayout, &prefix));
                }
                expected.push((stringSegment, &line));
                if count > 0 {
                    expected.push((stringLayout, &prefix));
                }
                expected.push((stringSegment, " 💡"));
                expected.push((stringLayout, &finalLayout));
                expected.push((stringDelimiter, "\"\"\""));
                expect(&source, &expected);
                let malformed = format!("\"\"\"{ending}{prefix}π{ending}{prefix} \"\"\"");
                reject(
                    &malformed,
                    3 + ending.len(),
                    "Invalid multiline indentation",
                );
            }
        }
    }
}

#[test]
fn ordinaryStringsStayWholeInTheDeclarationScan() {
    for source in [
        "\"\"",
        "\"\\nπ\"",
        "#\"\\(x)\"#",
        "\"\"\"\n  α\n  \"\"\"",
        "\"\"\"inline\"\"\"",
    ] {
        let tokens = Lexer.scan(source).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, literal);
        assert_eq!(tokens[0].span.text(source), Some(source));
    }
    for (source, reason) in [
        ("\"\\(1)\"", "Unsupported interpolation"),
        ("\"\"\"\na\\\nb\n\"\"\"", "Unsupported line continuation"),
        ("\"\\u{d800}\"", "Invalid Unicode escape"),
        ("#\"x\"##", "Excess closing hashes"),
    ] {
        assert_eq!(
            Lexer.tokens(&format!("π {source}")),
            Err(format!("{reason} at byte 3"))
        );
    }
}

#[test]
fn detachedRegexDelimitersProtectQuotedPatternsAndNestedExpressions() {
    for pattern in [
        "a", "\"", "\"\"\"", "a b", "a\\ ", "(abc)", "[)]", "🦀\\/", "a\\\"b", "a\\\\", "+",
        "x[y]()",
    ] {
        let source = format!("let r = /{pattern}/");
        expect(
            &source,
            &[
                (word, "let"),
                (whitespace, " "),
                (word, "r"),
                (whitespace, " "),
                (symbol, "="),
                (whitespace, " "),
                (symbol, "/"),
                (literal, pattern),
                (symbol, "/"),
            ],
        );
        let inner = format!("\"\\(/{pattern}/)\"");
        expect(
            &inner,
            &[
                (stringDelimiter, "\""),
                (stringDelimiter, "\\"),
                (symbol, "("),
                (symbol, "/"),
                (literal, pattern),
                (symbol, "/"),
                (symbol, ")"),
                (stringDelimiter, "\""),
            ],
        );
    }
    expect(
        "x /+/ y",
        &[
            (word, "x"),
            (whitespace, " "),
            (symbol, "/+/"),
            (whitespace, " "),
            (word, "y"),
        ],
    );
    expect(
        "a/b/c",
        &[
            (word, "a"),
            (symbol, "/"),
            (word, "b"),
            (symbol, "/"),
            (word, "c"),
        ],
    );
    expect(
        "/a// comment",
        &[(symbol, "/"), (word, "a"), (comment, "// comment")],
    );
    expect(
        "/a/* c */",
        &[(symbol, "/"), (word, "a"), (comment, "/* c */")],
    );
    expect(
        "/a /",
        &[(symbol, "/"), (word, "a"), (whitespace, " "), (symbol, "/")],
    );
    expect(
        "/ a/",
        &[(symbol, "/"), (whitespace, " "), (word, "a"), (symbol, "/")],
    );
    expect(
        "/a)/",
        &[(symbol, "/"), (word, "a"), (symbol, ")"), (symbol, "/")],
    );
    expect(
        "/a\nb/",
        &[
            (symbol, "/"),
            (word, "a"),
            (whitespace, "\n"),
            (word, "b"),
            (symbol, "/"),
        ],
    );
    expect("// x/", &[(comment, "// x/")]);
    expect("/* x */", &[(comment, "/* x */")]);
}

#[test]
fn aPrefixedPatternIsSeparateFromItsOperatorAndCannotHideADelimiter() {
    for prefix in ["!", "!!", "÷", "<", "&", "===", "...", "-"] {
        let source = format!("{prefix}/\"\"\"/");
        expect(
            &source,
            &[
                (symbol, prefix),
                (symbol, "/"),
                (literal, "\"\"\""),
                (symbol, "/"),
            ],
        );
    }
    for operator in ["/", "+/", ".", "./"] {
        let source = format!("\"\\(x{operator}y)\"");
        expect(
            &source,
            &[
                (stringDelimiter, "\""),
                (stringDelimiter, "\\"),
                (symbol, "("),
                (word, "x"),
                (symbol, operator),
                (word, "y"),
                (symbol, ")"),
                (stringDelimiter, "\""),
            ],
        );
    }
    expect(
        "\"\\(a /+/ b)\"",
        &[
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (word, "a"),
            (whitespace, " "),
            (symbol, "/+/"),
            (whitespace, " "),
            (word, "b"),
            (symbol, ")"),
            (stringDelimiter, "\""),
        ],
    );
    expect(
        "return /[)](ab)/",
        &[
            (word, "return"),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "[)](ab)"),
            (symbol, "/"),
        ],
    );
    expect(
        "/a\rb/",
        &[
            (symbol, "/"),
            (word, "a"),
            (whitespace, "\r"),
            (word, "b"),
            (symbol, "/"),
        ],
    );
    expect(
        "/a\\\nb/",
        &[
            (symbol, "/"),
            (word, "a"),
            (unknown, "\\"),
            (whitespace, "\n"),
            (word, "b"),
            (symbol, "/"),
        ],
    );
    expect("/\\//", &[(symbol, "/"), (literal, "\\/"), (symbol, "/")]);
    expect(
        "/[a])/",
        &[
            (symbol, "/"),
            (symbol, "["),
            (word, "a"),
            (symbol, "]"),
            (symbol, ")"),
            (symbol, "/"),
        ],
    );
    expect(
        "/\ttext/",
        &[
            (symbol, "/"),
            (whitespace, "\t"),
            (word, "text"),
            (symbol, "/"),
        ],
    );
    expect(
        "a / (b/c)",
        &[
            (word, "a"),
            (whitespace, " "),
            (symbol, "/"),
            (whitespace, " "),
            (symbol, "("),
            (word, "b"),
            (symbol, "/"),
            (word, "c"),
            (symbol, ")"),
        ],
    );
}

#[test]
fn interpolatedLinesUseTheFirstLineBreakOffsetAndIgnoreNestedText() {
    for ending in ["\r", "\n", "\r\n"] {
        for count in [0, 1, 11, 256] {
            let padding = " \t".repeat(count);
            let source = format!("\"\\(x{padding}{ending})\"");
            reject(&source, 4 + 2 * count, "Line break in interpolation");
            let note = format!("/* a{ending} */");
            let source = format!("\"\\(1 {note} + 2)\"");
            expect(
                &source,
                &[
                    (stringDelimiter, "\""),
                    (stringDelimiter, "\\"),
                    (symbol, "("),
                    (literal, "1"),
                    (whitespace, " "),
                    (TokenKind::comment, &note),
                    (whitespace, " "),
                    (symbol, "+"),
                    (whitespace, " "),
                    (literal, "2"),
                    (symbol, ")"),
                    (stringDelimiter, "\""),
                ],
            );
        }
    }
}

#[test]
fn generatedQuotedFragmentsEitherFailAtAScalarOrCoverTheOriginalBytes() {
    let parts = [
        "`",
        "a",
        "\"",
        "/",
        "\\",
        "💡",
        "//",
        "(",
        ")",
        "{",
        "}",
        "[",
        "]",
        "#",
        "é",
        "\r\n",
        "\"\"\"",
        "\n",
        "\r",
        "*/",
        "/*",
        "\\n",
        "\t",
        " ",
        "\\(",
        "\\#(",
        "\\\n",
        "0",
        "a\u{301}",
        "!",
        "// marker",
        "$0",
    ];
    let mut seed = 18241u32;
    for index in 0..4096 {
        let mut source = String::from(["\"\"\"\n", "\"\\(", "#\"", ""][index % 4]);
        for _ in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            source.push_str(parts[(seed >> 27) as usize]);
        }
        source.push_str(["\n\"\"\"", ")\"", "\"#", ""][index % 4]);
        match Lexer.scanForRules(&source) {
            Ok(tokens) => {
                let mut cursor = 0;
                for token in &tokens {
                    assert_eq!(token.span.start(), cursor);
                    assert!(token.span.end() > cursor);
                    assert!(source.is_char_boundary(token.span.end()));
                    cursor = token.span.end();
                }
                assert_eq!(cursor, source.len());
                assert_eq!(Token::validate(&source, &tokens), Ok(()));
                assert!(tokens.len() <= source.len());
            }
            Err(error) => {
                assert!(error.offset < source.len() && source.is_char_boundary(error.offset));
                assert!(error.reason.ends_with(&format!("at byte {}", error.offset)));
            }
        }
        if index % 128 == 0 {
            expect("x", &[(word, "x")]);
            reject("\"\\(x", 2, "Unterminated interpolation");
        }
    }
}

#[test]
fn nestedCodeKeepsItsOwnNumberContextAndLeavesTheOuterVersionListOpen() {
    expect(
        "@available(iOS 13.2,message:\"\\(2.5)\",macOS 14.2)",
        &[
            (symbol, "@"),
            (word, "available"),
            (symbol, "("),
            (word, "iOS"),
            (whitespace, " "),
            (literal, "13"),
            (symbol, "."),
            (literal, "2"),
            (symbol, ","),
            (word, "message"),
            (symbol, ":"),
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (literal, "2.5"),
            (symbol, ")"),
            (stringDelimiter, "\""),
            (symbol, ","),
            (word, "macOS"),
            (whitespace, " "),
            (literal, "14"),
            (symbol, "."),
            (literal, "2"),
            (symbol, ")"),
        ],
    );
    for (text, role) in [
        ("1", literal),
        ("abc", word),
        (")", symbol),
        ("]", symbol),
        ("}", symbol),
    ] {
        let source = format!("{text} /+/ b");
        expect(
            &source,
            &[
                (role, text),
                (whitespace, " "),
                (symbol, "/+/"),
                (whitespace, " "),
                (word, "b"),
            ],
        );
    }
    expect(
        "\"\" /+/ b",
        &[
            (stringDelimiter, "\""),
            (stringDelimiter, "\""),
            (whitespace, " "),
            (symbol, "/+/"),
            (whitespace, " "),
            (word, "b"),
        ],
    );
    expect(
        "/a/ /+/ b",
        &[
            (symbol, "/"),
            (literal, "a"),
            (symbol, "/"),
            (whitespace, " "),
            (symbol, "/+/"),
            (whitespace, " "),
            (word, "b"),
        ],
    );
}

#[test]
fn emptyMultilineRunsKeepInteriorBreaksAndPreserveSubsequentText() {
    for ending in ["\n", "\r", "\r\n"] {
        for count in [1, 2, 63, 4096] {
            let source = format!(
                "\"\"\"{ending}{}  x{ending}  \"\"\" y",
                ending.repeat(count)
            );
            let tokens = Lexer.scanForRules(&source);
            assert!(tokens.is_ok());
            let tokens = tokens.unwrap();
            assert_eq!(Token::validate(&source, &tokens), Ok(()));
            assert_eq!(tokens.len(), count + 8);
            assert_eq!(tokens[1].kind, stringLayout);
            for fragment in &tokens[2..count + 2] {
                assert_eq!(fragment.kind, stringSegment);
                assert_eq!(fragment.span.text(&source), Some(ending));
            }
            assert_eq!(tokens[count + 2].span.text(&source), Some("  "));
            assert_eq!(tokens[count + 3].span.text(&source), Some("x"));
            assert_eq!(tokens[count + 7].span.text(&source), Some("y"));
        }
    }
}

fn expectHereAndInInterpolation(source: &str, parts: &[(TokenKind, &str)]) {
    expect(source, parts);
    let mut wrapped = vec![
        (stringDelimiter, "\""),
        (stringDelimiter, "\\"),
        (symbol, "("),
    ];
    wrapped.extend_from_slice(parts);
    wrapped.extend([(symbol, ")"), (stringDelimiter, "\"")]);
    expect(&format!("\"\\({source})\""), &wrapped);
}

#[test]
fn postfixAndMemberOperandsKeepEverySlashInTheInfixOperator() {
    for operator in [
        "/+/", "-/+/", "+/+/", "!/+/", "/+/-", "/+/!", "/+/^", "÷/+/",
    ] {
        for gap in [" ", "\t", "  "] {
            for postfix in ["", "!", "?", "++", "÷", "..."] {
                let mut parts = vec![(word, "x")];
                if !postfix.is_empty() {
                    parts.push((symbol, postfix));
                }
                parts.extend([
                    (whitespace, " "),
                    (symbol, operator),
                    (whitespace, gap),
                    (word, "y"),
                ]);
                expectHereAndInInterpolation(&format!("x{postfix} {operator}{gap}y"), &parts);
            }
        }
    }
    for name in [
        "in", "try", "return", "switch", "where", "if", "guard", "operator", "await",
    ] {
        expectHereAndInInterpolation(
            &format!("S().{name} /+/ y"),
            &[
                (word, "S"),
                (symbol, "("),
                (symbol, ")"),
                (symbol, "."),
                (word, name),
                (whitespace, " "),
                (symbol, "/+/"),
                (whitespace, " "),
                (word, "y"),
            ],
        );
    }
    expectHereAndInInterpolation(
        "S(). /* m */ in /+/ y",
        &[
            (word, "S"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, "."),
            (whitespace, " "),
            (comment, "/* m */"),
            (whitespace, " "),
            (word, "in"),
            (whitespace, " "),
            (symbol, "/+/"),
            (whitespace, " "),
            (word, "y"),
        ],
    );
    for name in [
        "yield", "actor", "async", "some", "true", "false", "nil", "self", "Self", "Any", "super",
        "copy", "consume", "discard", "each", "sending",
    ] {
        expectHereAndInInterpolation(
            &format!("{name} /-/ y"),
            &[
                (word, name),
                (whitespace, " "),
                (symbol, "/-/"),
                (whitespace, " "),
                (word, "y"),
            ],
        );
    }
    for name in ["func", "operator"] {
        expect(
            &format!("{name} /(x: T) {{ x/2 }}"),
            &[
                (word, name),
                (whitespace, " "),
                (symbol, "/"),
                (symbol, "("),
                (word, "x"),
                (symbol, ":"),
                (whitespace, " "),
                (word, "T"),
                (symbol, ")"),
                (whitespace, " "),
                (symbol, "{"),
                (whitespace, " "),
                (word, "x"),
                (symbol, "/"),
                (literal, "2"),
                (whitespace, " "),
                (symbol, "}"),
            ],
        );
    }
}

#[test]
fn statementKeywordsAndTrySuffixesAllowPatternsMadeOfOperators() {
    for keyword in [
        "as",
        "await",
        "associatedtype",
        "break",
        "case",
        "catch",
        "class",
        "continue",
        "default",
        "defer",
        "deinit",
        "do",
        "else",
        "enum",
        "extension",
        "fallthrough",
        "fileprivate",
        "for",
        "guard",
        "if",
        "import",
        "in",
        "init",
        "inout",
        "internal",
        "is",
        "let",
        "precedencegroup",
        "private",
        "protocol",
        "public",
        "repeat",
        "rethrows",
        "return",
        "static",
        "struct",
        "subscript",
        "switch",
        "throw",
        "throws",
        "try",
        "typealias",
        "var",
        "where",
        "while",
    ] {
        expectHereAndInInterpolation(
            &format!("{keyword} /-/"),
            &[
                (word, keyword),
                (whitespace, " "),
                (symbol, "/"),
                (literal, "-"),
                (symbol, "/"),
            ],
        );
    }
    expectHereAndInInterpolation(
        "yield /-/.name",
        &[
            (word, "yield"),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "-"),
            (symbol, "/"),
            (symbol, "."),
            (word, "name"),
        ],
    );
    for mark in ["!", "?"] {
        expectHereAndInInterpolation(
            &format!("try{mark} /-/"),
            &[
                (word, "try"),
                (symbol, mark),
                (whitespace, " "),
                (symbol, "/"),
                (literal, "-"),
                (symbol, "/"),
            ],
        );
    }
    for name in ["#if", "#else", "#elseif", "#endif"] {
        expect(
            &format!("{name} /-/"),
            &[
                (symbol, name),
                (whitespace, " "),
                (symbol, "/"),
                (literal, "-"),
                (symbol, "/"),
            ],
        );
    }
    for separator in ["=", ";", ",", ":"] {
        expectHereAndInInterpolation(
            &format!("x{separator} /-/"),
            &[
                (word, "x"),
                (symbol, separator),
                (whitespace, " "),
                (symbol, "/"),
                (literal, "-"),
                (symbol, "/"),
            ],
        );
    }
    for (open, close) in [("(", ")"), ("[", "]"), ("{", "}")] {
        expectHereAndInInterpolation(
            &format!("f{open} /-/{close}"),
            &[
                (word, "f"),
                (symbol, open),
                (whitespace, " "),
                (symbol, "/"),
                (literal, "-"),
                (symbol, "/"),
                (symbol, close),
            ],
        );
    }
    expectHereAndInInterpolation(
        "x + /-/",
        &[
            (word, "x"),
            (whitespace, " "),
            (symbol, "+"),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "-"),
            (symbol, "/"),
        ],
    );
    expectHereAndInInterpolation(
        "let r = !/+/",
        &[
            (word, "let"),
            (whitespace, " "),
            (word, "r"),
            (whitespace, " "),
            (symbol, "="),
            (whitespace, " "),
            (symbol, "!"),
            (symbol, "/"),
            (literal, "+"),
            (symbol, "/"),
        ],
    );
    expectHereAndInInterpolation(
        "case let t where /-/ ~= t",
        &[
            (word, "case"),
            (whitespace, " "),
            (word, "let"),
            (whitespace, " "),
            (word, "t"),
            (whitespace, " "),
            (word, "where"),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "-"),
            (symbol, "/"),
            (whitespace, " "),
            (symbol, "~="),
            (whitespace, " "),
            (word, "t"),
        ],
    );
}

#[test]
fn aDetachedSlashCannotCloseAnInterpolationEarly() {
    for tail in [
        "+/y", "+/(abc)", "+/a)b/", "/+/b", "/+/a)b/", "-/+/b", "÷/+/(a)", "/-/",
    ] {
        reject(
            &format!("\"\\(x {tail})\""),
            5,
            "Ambiguous interpolation slash",
        );
    }
    for ending in ["\n", "\r", "\r\n"] {
        reject(
            &format!("\"\"\"\n\\(x +/a{ending}b/)\n\"\"\""),
            8,
            "Ambiguous interpolation slash",
        );
    }
    expectHereAndInInterpolation(
        "x +/ y",
        &[
            (word, "x"),
            (whitespace, " "),
            (symbol, "+/"),
            (whitespace, " "),
            (word, "y"),
        ],
    );
    expectHereAndInInterpolation("x+/y", &[(word, "x"), (symbol, "+/"), (word, "y")]);
}

#[test]
fn tabsSeparateSwiftOperandsAndNestedClassesProtectParentheses() {
    expectHereAndInInterpolation(
        "/a\t/ b",
        &[
            (symbol, "/"),
            (word, "a"),
            (whitespace, "\t"),
            (symbol, "/"),
            (whitespace, " "),
            (word, "b"),
        ],
    );
    expectHereAndInInterpolation(
        "/a\tb/",
        &[
            (symbol, "/"),
            (word, "a"),
            (whitespace, "\t"),
            (word, "b"),
            (symbol, "/"),
        ],
    );
    expectHereAndInInterpolation("/a b/", &[(symbol, "/"), (literal, "a b"), (symbol, "/")]);
    for depth in [1, 2, 3, 64, 4096] {
        let body = format!("{}[a]){}", "[".repeat(depth), "]".repeat(depth));
        expectHereAndInInterpolation(
            &format!("/{body}/"),
            &[(symbol, "/"), (literal, &body), (symbol, "/")],
        );
    }
}

#[test]
fn aNonExpressionSeparatorKeepsAnOperatorIntact() {
    for mark in [
        ".",
        "->",
        "@",
        "#available",
        "#unavailable",
        "#sourceLocation",
    ] {
        expect(
            &format!("{mark} /-/ y"),
            &[
                (symbol, mark),
                (whitespace, " "),
                (symbol, "/-/"),
                (whitespace, " "),
                (word, "y"),
            ],
        );
    }
    expectHereAndInInterpolation(
        "S().operator /name/",
        &[
            (word, "S"),
            (symbol, "("),
            (symbol, ")"),
            (symbol, "."),
            (word, "operator"),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "name"),
            (symbol, "/"),
        ],
    );
}

#[test]
fn hashDelimitedPatternsKeepTheSlashesAndEachHashRunSeparate() {
    for count in [1, 2, 3, 7, 31, 128, 4096] {
        let hashes = "#".repeat(count);
        let shorter = "#".repeat(count - 1);
        let partial = format!("a/{shorter}b");
        let protected = format!("a\\/{hashes}b");
        for pattern in [
            "a",
            " ",
            " \t",
            "\tπ",
            "🐝",
            "a/b",
            "()",
            "[)]",
            "/*",
            "//",
            "\"\"\"",
            "try! e as! Int fallthrough",
            "\\\\",
            "\\(x)",
            &partial,
            &protected,
        ] {
            let source = format!("{hashes}/{pattern}/{hashes}");
            expect(
                &source,
                &[
                    (patternDelimiter, &hashes),
                    (patternDelimiter, "/"),
                    (literal, pattern),
                    (patternDelimiter, "/"),
                    (patternDelimiter, &hashes),
                ],
            );
            assert_eq!(
                Lexer.tokens(&source),
                Err("Unsupported regex delimiter at byte 0".into())
            );
            reject(&format!("π {source}#"), 3, "Excess regex closing hashes");
            reject(
                &format!("π {hashes}/{pattern}/{shorter}"),
                3,
                "Unterminated regex literal",
            );
        }
        expect(
            &format!("{hashes}//{hashes}"),
            &[
                (patternDelimiter, &hashes),
                (patternDelimiter, "/"),
                (patternDelimiter, "/"),
                (patternDelimiter, &hashes),
            ],
        );
    }
}

#[test]
fn onlyAnUnescapedSlashWithEnoughHashesCanCloseAPattern() {
    for count in 0..=32 {
        let escapes = "\\".repeat(count);
        let head = format!("##/🙂{escapes}/##");
        if count % 2 == 0 {
            let body = format!("🙂{escapes}");
            expect(
                &head,
                &[
                    (patternDelimiter, "##"),
                    (patternDelimiter, "/"),
                    (literal, &body),
                    (patternDelimiter, "/"),
                    (patternDelimiter, "##"),
                ],
            );
        } else {
            reject(&head, 0, "Unterminated regex literal");
            let body = format!("🙂{escapes}/##one/#two");
            expect(
                &format!("{head}one/#two/##"),
                &[
                    (patternDelimiter, "##"),
                    (patternDelimiter, "/"),
                    (literal, &body),
                    (patternDelimiter, "/"),
                    (patternDelimiter, "##"),
                ],
            );
        }
    }
    let marks = "#".repeat(4096);
    let pattern = format!("/{}x", "#".repeat(4095)).repeat(128);
    expect(
        &format!("{marks}/{pattern}/{marks}"),
        &[
            (patternDelimiter, &marks),
            (patternDelimiter, "/"),
            (literal, &pattern),
            (patternDelimiter, "/"),
            (patternDelimiter, &marks),
        ],
    );
}

#[test]
fn multilinePatternsKeepLayoutAndRequireAnIndentedClosingLine() {
    for start in ["", " ", "\t", "  \t "] {
        for gap in ["\n", "\r", "\r\n"] {
            for prefix in ["", " ", "\t ", "\t\t"] {
                let body = format!("{start}{gap}π\t \"\"\"\\{gap}  x{gap}{prefix}");
                expect(
                    &format!("#/{body}/#"),
                    &[
                        (patternDelimiter, "#"),
                        (patternDelimiter, "/"),
                        (literal, &body),
                        (patternDelimiter, "/"),
                        (patternDelimiter, "#"),
                    ],
                );
                reject(
                    &format!("a #/{start}{gap}x{prefix}/#"),
                    2,
                    "Misplaced multiline regex delimiter",
                );
                reject(
                    &format!("a #/{start}x{gap}{prefix}/#"),
                    2,
                    "Unterminated regex literal",
                );
                reject(
                    &format!("a #/{start}x\\{gap}{prefix}/#"),
                    2,
                    "Unterminated regex literal",
                );
                reject(
                    &format!("a #/{start}{gap}π{gap}{prefix}/"),
                    2,
                    "Unterminated regex literal",
                );
                reject(
                    &format!("a #/{start}{gap}π{gap}{prefix}/##"),
                    2,
                    "Excess regex closing hashes",
                );
            }
        }
    }
}

#[test]
fn invalidPatternControlsReportTheOriginalByteWithoutAnyTokens() {
    for byte in (0u8..32).chain([127]) {
        if matches!(byte, b'\n' | b'\r') {
            continue;
        }
        let scalar = char::from(byte);
        reject(
            &format!("π #/🙂{scalar}/#"),
            9,
            "Control character in regex literal",
        );
        reject(
            &format!("π #/🙂\\{scalar}/#"),
            10,
            "Control character in regex literal",
        );
        if byte != 9 {
            reject(
                &format!("π #/\n🙂{scalar}\n/#"),
                10,
                "Control character in regex literal",
            );
        }
    }
}

#[test]
fn regexDelimitersKeepInterpolationsAndFollowingOperatorsInTheirOwnContext() {
    expect(
        "\"\\(#/[)]/#)\"",
        &[
            (stringDelimiter, "\""),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (patternDelimiter, "#"),
            (patternDelimiter, "/"),
            (literal, "[)]"),
            (patternDelimiter, "/"),
            (patternDelimiter, "#"),
            (symbol, ")"),
            (stringDelimiter, "\""),
        ],
    );
    expect(
        "#/x/#!+x",
        &[
            (patternDelimiter, "#"),
            (patternDelimiter, "/"),
            (literal, "x"),
            (patternDelimiter, "/"),
            (patternDelimiter, "#"),
            (symbol, "!"),
            (symbol, "+"),
            (word, "x"),
        ],
    );
    expect(
        ".#/r/# 1.25",
        &[
            (symbol, "."),
            (patternDelimiter, "#"),
            (patternDelimiter, "/"),
            (literal, "r"),
            (patternDelimiter, "/"),
            (patternDelimiter, "#"),
            (whitespace, " "),
            (literal, "1.25"),
        ],
    );
    expect(
        "#/r/# -/+/ x",
        &[
            (patternDelimiter, "#"),
            (patternDelimiter, "/"),
            (literal, "r"),
            (patternDelimiter, "/"),
            (patternDelimiter, "#"),
            (whitespace, " "),
            (symbol, "-/+/"),
            (whitespace, " "),
            (word, "x"),
        ],
    );
    expect(
        "\"\"\"\n\\(#/\nπ\n/#)\n\"\"\"",
        &[
            (stringDelimiter, "\"\"\""),
            (stringLayout, "\n"),
            (stringDelimiter, "\\"),
            (symbol, "("),
            (patternDelimiter, "#"),
            (patternDelimiter, "/"),
            (literal, "\nπ\n"),
            (patternDelimiter, "/"),
            (patternDelimiter, "#"),
            (symbol, ")"),
            (stringLayout, "\n"),
            (stringDelimiter, "\"\"\""),
        ],
    );
    reject("\"\\(#/a/)\"", 3, "Unterminated regex literal");
    for gap in ["\r", "\n", "\r\n"] {
        reject(
            &format!("\"\\(#/{gap}a{gap}/#)\""),
            5,
            "Line break in interpolation",
        );
        reject(
            &format!("\"\\(#/ \t{gap}a{gap}/#)\""),
            7,
            "Line break in interpolation",
        );
        reject(
            &format!("π \"\\(##/  \t {gap}a{gap}/##)\""),
            13,
            "Line break in interpolation",
        );
    }
}

#[test]
fn aLineBreakEndsAnEscapeBeforeTheNextPatternDelimiter() {
    for ending in ["\n", "\r", "\r\n"] {
        for width in [1, 2, 3, 4, 7, 32, 63] {
            let slashes = "\\".repeat(width);
            for marks in ["#", "##", "####"] {
                let body = format!("{ending}x{slashes}{ending}");
                let pattern = format!("{marks}/{body}/{marks}");
                expect(
                    &format!("{pattern} x {pattern}"),
                    &[
                        (patternDelimiter, marks),
                        (patternDelimiter, "/"),
                        (literal, &body),
                        (patternDelimiter, "/"),
                        (patternDelimiter, marks),
                        (whitespace, " "),
                        (word, "x"),
                        (whitespace, " "),
                        (patternDelimiter, marks),
                        (patternDelimiter, "/"),
                        (literal, &body),
                        (patternDelimiter, "/"),
                        (patternDelimiter, marks),
                    ],
                );
                reject(
                    &format!("{marks}/{body}\\/{marks}"),
                    0,
                    "Unterminated regex literal",
                );
            }
        }
    }
}

#[test]
fn slashArgumentsKeepTheirSpellingAndTheNextArgument() {
    for operation in ["/", "/=", "/+", "+/", "./", "÷/", "/?", "/!", "+/-", "/++"] {
        expectHereAndInInterpolation(operation, &[(symbol, operation)]);
        for prefix in ["", " ", "/* ) */", "\t"] {
            for suffix in ["", " ", "\t", " /*(*/", "/* outer /* ) */ inner */"] {
                if operation.ends_with('/') && suffix.starts_with('/') {
                    continue;
                }
                let mut parts = vec![(word, "apply"), (symbol, "(")];
                if !prefix.is_empty() {
                    parts.push((
                        if prefix.starts_with('/') {
                            comment
                        } else {
                            whitespace
                        },
                        prefix,
                    ));
                }
                parts.push((symbol, operation));
                if suffix.starts_with(" /*") {
                    parts.extend([(whitespace, " "), (comment, "/*(*/")]);
                } else if !suffix.is_empty() {
                    parts.push((
                        if suffix.starts_with('/') {
                            comment
                        } else {
                            whitespace
                        },
                        suffix,
                    ));
                }
                parts.push((symbol, ")"));
                expectHereAndInInterpolation(
                    &format!("apply({prefix}{operation}{suffix})"),
                    &parts,
                );
            }
        }
        expectHereAndInInterpolation(
            &format!("apply(op:{operation},x)"),
            &[
                (word, "apply"),
                (symbol, "("),
                (word, "op"),
                (symbol, ":"),
                (symbol, operation),
                (symbol, ","),
                (word, "x"),
                (symbol, ")"),
            ],
        );
        expectHereAndInInterpolation(
            &format!("apply(x,/* gap */{operation})"),
            &[
                (word, "apply"),
                (symbol, "("),
                (word, "x"),
                (symbol, ","),
                (comment, "/* gap */"),
                (symbol, operation),
                (symbol, ")"),
            ],
        );
    }
}

#[test]
fn completePatternsWinOverOperatorArguments() {
    for body in [",", ",x", ",try! g()", "+", ",[)]"] {
        expectHereAndInInterpolation(
            &format!("apply(/{body}/)"),
            &[
                (word, "apply"),
                (symbol, "("),
                (symbol, "/"),
                (literal, body),
                (symbol, "/"),
                (symbol, ")"),
            ],
        );
    }
    expectHereAndInInterpolation(
        "apply(/, /try!/)",
        &[
            (word, "apply"),
            (symbol, "("),
            (symbol, "/"),
            (symbol, ","),
            (whitespace, " "),
            (symbol, "/"),
            (literal, "try!"),
            (symbol, "/"),
            (symbol, ")"),
        ],
    );
    expectHereAndInInterpolation(
        "apply(/, 8 / 2)",
        &[
            (word, "apply"),
            (symbol, "("),
            (symbol, "/"),
            (symbol, ","),
            (whitespace, " "),
            (literal, "8"),
            (whitespace, " "),
            (symbol, "/"),
            (whitespace, " "),
            (literal, "2"),
            (symbol, ")"),
        ],
    );
}

#[test]
fn unresolvedSlashesStillStopAtTheOriginalOperator() {
    for (fragment, offset) in [
        ("x /", 5),
        ("x + /", 7),
        ("f(x /)", 7),
        ("f(/y)", 5),
        ("f(x, /y)", 8),
        ("f(op: ÷/b)", 9),
        ("f(/+ /* ) */ x)", 5),
        ("f(/+ /* ) */ /* unclosed)", 5),
        ("f([x,/, y])", 8),
        ("f({x,/, y})", 8),
        ("f(x, /;)", 8),
        ("f(x, /+ /* , */ /)", 8),
        ("f(/+ =)", 5),
    ] {
        reject(
            &format!("\"\\({fragment})\""),
            offset,
            "Ambiguous interpolation slash",
        );
        reject(
            &format!("π \"\\({fragment})\""),
            offset + 3,
            "Ambiguous interpolation slash",
        );
        expectHereAndInInterpolation(
            "f(/)",
            &[(word, "f"), (symbol, "("), (symbol, "/"), (symbol, ")")],
        );
    }
    reject("\"\\(f(/, [))\"", 9, "Mismatched interpolation delimiter");
}

#[test]
fn multilineOperatorArgumentsKeepAllCommentsAndPhysicalBreaks() {
    for ending in ["\n", "\r", "\r\n"] {
        let body = format!("apply(/+ // ){ending} /*(*/ /*)*/ )");
        let source = format!("\"\"\"{ending}\\({body}){ending}\"\"\"");
        expect(
            &source,
            &[
                (stringDelimiter, "\"\"\""),
                (stringLayout, ending),
                (stringDelimiter, "\\"),
                (symbol, "("),
                (word, "apply"),
                (symbol, "("),
                (symbol, "/+"),
                (whitespace, " "),
                (comment, "// )"),
                (whitespace, &format!("{ending} ")),
                (comment, "/*(*/"),
                (whitespace, " "),
                (comment, "/*)*/"),
                (whitespace, " "),
                (symbol, ")"),
                (symbol, ")"),
                (stringLayout, ending),
                (stringDelimiter, "\"\"\""),
            ],
        );
        reject(
            &format!("\"\\({body})\""),
            16,
            "Line break in interpolation",
        );
        reject("\"\\(apply(/+ // )", 9, "Ambiguous interpolation slash");
    }
    let nested = format!("{}{}", "/*".repeat(4096), "*/".repeat(4096));
    expectHereAndInInterpolation(
        &format!("f(/+{nested})"),
        &[
            (word, "f"),
            (symbol, "("),
            (symbol, "/+"),
            (comment, &nested),
            (symbol, ")"),
        ],
    );
}

#[test]
fn ruleScansKeepDetachedCombiningMarksWithTheRecoveredName() {
    for mark in [
        "\u{300}", "\u{301}", "\u{36f}", "\u{1dc0}", "\u{1dff}", "\u{20d0}", "\u{20ff}",
        "\u{fe20}", "\u{fe2f}", "\u{300}",
    ] {
        for tail in [
            "",
            "try",
            "as",
            "fallthrough",
            "_$7",
            "\u{300}try",
            "💡as",
            "1$as",
            "",
        ] {
            let name = format!("{mark}{tail}");
            expect(&format!("{name}!"), &[(word, &name), (symbol, "!")]);
        }
        let op = format!("+{mark}");
        expect(&format!("{op}try"), &[(symbol, &op), (word, "try")]);
        expect(
            &format!("{mark} try"),
            &[(word, mark), (whitespace, " "), (word, "try")],
        );
        let declaration = format!("{mark}try");
        let tokens = Lexer.tokens(&declaration).unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, unknown);
        assert_eq!(tokens[0].span.text(&declaration), Some(mark));
        assert_eq!(tokens[1].kind, word);
        assert_eq!(tokens[1].span.text(&declaration), Some("try"));
    }
    expect("\u{2003}try", &[(unknown, "\u{2003}"), (word, "try")]);
    expect("\u{feff}try", &[(unknown, "\u{feff}"), (word, "try")]);
    expect("1try", &[(literal, "1"), (word, "try")]);
    expect("$", &[(unknown, "$")]);
    let name = format!("{}as", "\u{301}".repeat(4096));
    expect(&format!("{name}!"), &[(word, &name), (symbol, "!")]);
}

#[test]
fn aRawFinalContinuationKeepsItsEscapeAndClosingIndentationTogether() {
    for newline in ["\n", "\r", "\r\n"] {
        for hashes in ["#", "##", "####"] {
            for indentation in ["", "  ", "\t"] {
                for gap in ["", " ", "\t"] {
                    let end = format!("\\{hashes}{gap}{newline}{indentation}");
                    for value in ["", " ", "x"] {
                        let source = format!(
                            "{hashes}\"\"\"{newline}{indentation}{value}{end}\"\"\"{hashes}"
                        );
                        let mut parts = vec![
                            (stringDelimiter, hashes),
                            (stringDelimiter, "\"\"\""),
                            (stringLayout, newline),
                        ];
                        if !indentation.is_empty() {
                            parts.push((stringLayout, indentation));
                        }
                        if !value.is_empty() {
                            parts.push((stringSegment, value));
                        }
                        parts.extend([
                            (stringLayout, end.as_str()),
                            (stringDelimiter, "\"\"\""),
                            (stringDelimiter, hashes),
                        ]);
                        expect(&source, &parts);
                    }
                }
            }
        }
    }
}

#[test]
fn aFinalContinuationStillRequiresMatchingHashesAndIndentation() {
    for newline in ["\n", "\r", "\r\n"] {
        reject(
            &format!("\"\"\"{newline}  \\ \t{newline}  \"\"\""),
            0,
            "Continuation before closing delimiter",
        );
        reject(
            &format!("#\"\"\"{newline} \\#{newline}  \"\"\"#"),
            4 + newline.len(),
            "Invalid multiline indentation",
        );
        reject(
            &format!("#\"\"\"{newline}\\##{newline}\"\"\"#"),
            0,
            "Invalid string escape",
        );
        expect(
            &format!("##\"\"\"{newline}\\#{newline}\"\"\"##"),
            &[
                (stringDelimiter, "##"),
                (stringDelimiter, "\"\"\""),
                (stringLayout, newline),
                (stringSegment, "\\#"),
                (stringLayout, newline),
                (stringDelimiter, "\"\"\""),
                (stringDelimiter, "##"),
            ],
        );
    }
}

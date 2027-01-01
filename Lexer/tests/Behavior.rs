//! Golden Swift fragments with offsets independent of the scanner.
use Entities::TokenKind;
use Entities::TokenKind::*;
use Lexer::Lexer;

fn expect(source: &str, parts: &[(TokenKind, &str)]) {
    let tokens = Lexer.tokens(source).unwrap();
    assert_eq!(tokens.len(), parts.len(), "{source:?}");
    let mut offset = 0;
    for (token, (kind, spelling)) in tokens.iter().zip(parts) {
        assert_eq!(token.kind, *kind, "{source:?} byte {offset}");
        assert_eq!(token.span.start(), offset);
        offset += spelling.len();
        assert_eq!(token.span.end(), offset, "{source:?}");
        assert_eq!(token.span.text(source), Some(*spelling));
    }
    assert_eq!(offset, source.len());
}

fn error(source: &str, message: &str) {
    assert_eq!(Lexer.tokens(source), Err(message.to_owned()), "{source:?}");
}

#[test]
fn nestedCommentsAndLineEndingsKeepExactBoundaries() {
    expect("/*α/*x*/β*/x", &[(comment, "/*α/*x*/β*/"), (word, "x")]);
    error("é /*a/*b*/", "Unterminated block comment at byte 3");
    expect(
        "/**/// text\rlet",
        &[
            (comment, "/**/"),
            (comment, "// text"),
            (whitespace, "\r"),
            (word, "let"),
        ],
    );
    error("a*/", "Unexpected comment terminator at byte 1");
    expect(
        "//z\n//",
        &[(comment, "//z"), (whitespace, "\n"), (comment, "//")],
    );
    error("/*/", "Unterminated block comment at byte 0");
    expect("/*/* */*/", &[(comment, "/*/* */*/")]);
}

#[test]
fn delimiterCountsDistinguishRawTextFromEscapes() {
    for text in [
        "\"\"",
        "\"// /* = */\"",
        "\"\\\"\"",
        "\"\\\\\"",
        "\"\\0\\r\\t\\n\\'\"",
        "#\"\\(let x=1)\"#",
        "##\"a \"# and \\#(x)\"##",
        "##\"a \\##\" b\"##",
        "\"\"\"\nlet x=1\n\"\"\"",
        "#\"\"\"\r\n/*x*/\r\n\"\"\"#",
    ] {
        expect(text, &[(literal, text)]);
    }
    error("x #\"missing\"", "Unterminated string at byte 2");
    error("\"x\n\"", "Line break in string at byte 0");
    error("\"x\r\"", "Line break in string at byte 0");
    error("\"bad\\q\"", "Invalid string escape at byte 0");
    error("\"x\\", "Invalid string escape at byte 0");
    error("##\"x\"###", "Excess closing hashes at byte 0");
    error("\"\\(value)\"", "Unsupported interpolation at byte 0");
    error("#\"\\#(value)\"#", "Unsupported interpolation at byte 0");
    expect(
        "##\"x\"##//ok",
        &[(literal, "##\"x\"##"), (comment, "//ok")],
    );
}

#[test]
fn unicodeEscapesRequireOneScalarAndBalancedBraces() {
    for digits in ["0", "1f600", "00000041", "10FFFF"] {
        let value = format!("\"\\u{{{digits}}}\"");
        expect(&value, &[(literal, &value)]);
    }
    for digits in ["", "g", "123z", "d800", "110000", "000000041"] {
        error(
            &format!("\"\\u{{{digits}}}\""),
            "Invalid Unicode escape at byte 0",
        );
    }
    error("\"\\u{41\"", "Invalid Unicode escape at byte 0");
}

#[test]
fn identifiersSeparateCombiningMarksAndOperatorRanges() {
    expect(
        "\u{feff}let café2=1_2",
        &[
            (unknown, "\u{feff}"),
            (word, "let"),
            (whitespace, " "),
            (word, "café2"),
            (symbol, "="),
            (literal, "1_2"),
        ],
    );
    for name in [
        "_",
        "_1",
        "💡",
        "a\u{301}",
        "水",
        "A\u{1dc0}",
        "é\u{fe20}",
        "a\u{20d0}",
        "a\u{200d}b",
        "\u{efffd}",
    ] {
        expect(name, &[(word, name)]);
    }
    for text in [
        "\u{300}",
        "\u{1fffe}",
        "\u{efffe}",
        "\u{f0000}",
        "\u{2000}",
        "$",
    ] {
        expect(text, &[(unknown, text)]);
    }
    for op in [
        "==",
        "=-",
        "!=",
        "..<",
        "...",
        "⊕=",
        "→",
        "+\u{301}",
        "×\u{fe0f}",
        "=\u{e0100}",
    ] {
        expect(op, &[(symbol, op)]);
    }
    expect("=.x", &[(symbol, "="), (symbol, "."), (word, "x")]);
    expect(
        "+/* x */-//end",
        &[
            (symbol, "+"),
            (comment, "/* x */"),
            (symbol, "-"),
            (comment, "//end"),
        ],
    );
    error("+*/", "Unexpected comment terminator at byte 1");
}

#[test]
fn directivesAndUnknownPunctuationAlwaysAdvance() {
    expect(
        "#if X\n#endif",
        &[
            (symbol, "#if"),
            (whitespace, " "),
            (word, "X"),
            (whitespace, "\n"),
            (symbol, "#endif"),
        ],
    );
    expect("##x#", &[(unknown, "##"), (word, "x"), (unknown, "#")]);
    error("#/a/#", "Unsupported regex delimiter at byte 0");
    for item in ["(", ")", "{", "}", "[", "]", ",", ":", ";", "@"] {
        expect(item, &[(symbol, item)]);
    }
    expect(
        " \t\n\r\u{b}\u{c}\0",
        &[(whitespace, " \t\n\r\u{b}\u{c}\0")],
    );
    expect("", &[]);
}

#[test]
fn swiftRangesDoNotFollowGenericAlphabeticCategories() {
    for (value, kind) in [
        (0xa7, symbol),
        (0xa8, word),
        (0xa9, symbol),
        (0xaa, word),
        (0x2ff, word),
        (0x300, unknown),
        (0x36f, unknown),
        (0x370, word),
        (0x1dbf, word),
        (0x1dc0, unknown),
        (0x1dff, unknown),
        (0x1e00, word),
        (0x218f, word),
        (0x2190, symbol),
        (0x23ff, symbol),
        (0x2400, unknown),
        (0x2775, symbol),
        (0x2776, word),
        (0x2793, word),
        (0x2794, symbol),
        (0x3003, symbol),
        (0x3004, word),
        (0x3030, symbol),
        (0x3031, word),
        (0x10000, word),
        (0x1fffd, word),
        (0x1fffe, unknown),
        (0x20000, word),
    ] {
        let scalar = char::from_u32(value).unwrap().to_string();
        expect(&scalar, &[(kind, &scalar)]);
    }
}

#[test]
fn rawQuotePrefixesCannotHideAFollowingDeclaration() {
    for token in ["#\"\"\"#", "#\"\"\"x\"#", "##\"\"\"##", "#\"\"\"\\#\"\"#"] {
        expect(token, &[(literal, token)]);
    }
    expect(
        "#\"\"\"#\nlet hidden=1\n#\"\"\"#",
        &[
            (literal, "#\"\"\"#"),
            (whitespace, "\n"),
            (word, "let"),
            (whitespace, " "),
            (word, "hidden"),
            (symbol, "="),
            (literal, "1"),
            (whitespace, "\n"),
            (literal, "#\"\"\"#"),
        ],
    );
    for token in ["#\"\"\"\nbefore \"# after\n\"\"\"#", "#\"\"\"\rx\r\"\"\"#"] {
        expect(token, &[(literal, token)]);
    }
    error("#\"\"\"x\n\"\"\"#", "Line break in string at byte 0");
}

#[test]
fn compilerRejectedScalarsStayOutsideNames() {
    expect("\u{fff8}x", &[(word, "\u{fff8}x")]);
    for value in 0xfff9..=0xfffd {
        let scalar = char::from_u32(value).unwrap().to_string();
        expect(
            &format!("a{scalar}z"),
            &[(word, "a"), (unknown, &scalar), (word, "z")],
        );
    }
}

#[test]
fn lineContinuationCannotExposeTheNextLine() {
    for text in ["\"\"\"\nx\\\ny\n\"\"\"", "#\"\"\"\nx\\#   \r\ny\n\"\"\"#"] {
        error(text, "Unsupported line continuation at byte 0");
    }
}

#[test]
fn alternatingFragmentsCannotHideAPartialFailure() {
    for prefix in ["a", "é", "水", "💡"] {
        let valid = format!("{prefix}\"ok\"");
        expect(&valid, &[(word, prefix), (literal, "\"ok\"")]);
        let bad = format!("{valid}/*");
        error(
            &bad,
            &format!("Unterminated block comment at byte {}", prefix.len() + 4),
        );
    }
}

#[test]
fn attachedPostfixMarksDoNotBecomeComparisonOperators() {
    expect(
        "x!=1",
        &[(word, "x"), (symbol, "!"), (symbol, "="), (literal, "1")],
    );
    expect(
        "x != 1",
        &[
            (word, "x"),
            (whitespace, " "),
            (symbol, "!="),
            (whitespace, " "),
            (literal, "1"),
        ],
    );
    expect(
        "x?!==y",
        &[
            (word, "x"),
            (symbol, "?"),
            (symbol, "!"),
            (symbol, "=="),
            (word, "y"),
        ],
    );
    expect("x+!=y", &[(word, "x"), (symbol, "+!="), (word, "y")]);
    expect(
        "x/**/!= y",
        &[
            (word, "x"),
            (comment, "/**/"),
            (symbol, "!="),
            (whitespace, " "),
            (word, "y"),
        ],
    );
    expect(
        "x//a\r\n?+",
        &[
            (word, "x"),
            (comment, "//a"),
            (whitespace, "\r\n"),
            (symbol, "?+"),
        ],
    );
    expect("!=", &[(symbol, "!=")]);
    for boundary in ["(", "[", "{", ",", ";", ":"] {
        expect(
            &format!("{boundary}?="),
            &[(symbol, boundary), (symbol, "?=")],
        );
    }
    for end in [")", "]", "}"] {
        expect(
            &format!("{end}!+"),
            &[(symbol, end), (symbol, "!"), (symbol, "+")],
        );
    }
}

#[test]
fn finalWhitespaceByteDeterminesPostfixAttachment() {
    for gap in ["\u{b}", "\u{c}", " \u{c}", "\t\u{b}"] {
        expect(
            &format!("x{gap}!=2"),
            &[
                (word, "x"),
                (whitespace, gap),
                (symbol, "!"),
                (symbol, "="),
                (literal, "2"),
            ],
        );
    }
    for gap in ["\u{b} ", "\u{c}\t", "\u{b}\r\n"] {
        expect(
            &format!("x{gap}!= 2"),
            &[
                (word, "x"),
                (whitespace, gap),
                (symbol, "!="),
                (whitespace, " "),
                (literal, "2"),
            ],
        );
    }
    expect(
        "x!\u{feff}?<y",
        &[
            (word, "x"),
            (symbol, "!"),
            (unknown, "\u{feff}"),
            (symbol, "?"),
            (symbol, "<"),
            (word, "y"),
        ],
    );
    expect(
        "\u{feff}!=",
        &[(unknown, "\u{feff}"), (symbol, "!"), (symbol, "=")],
    );
}

#[test]
fn nonbreakingSpaceSeparatesEvenAfterAnAttachedByte() {
    expect(
        "x\u{a0}!= 2",
        &[
            (word, "x"),
            (unknown, "\u{a0}"),
            (symbol, "!="),
            (whitespace, " "),
            (literal, "2"),
        ],
    );
    for gap in [" ", "\u{c}"] {
        expect(
            &format!("x{gap}\u{a0}?< y"),
            &[
                (word, "x"),
                (whitespace, gap),
                (unknown, "\u{a0}"),
                (symbol, "?<"),
                (whitespace, " "),
                (word, "y"),
            ],
        );
    }
    expect(
        "x\u{a0}\u{b}!=2",
        &[
            (word, "x"),
            (unknown, "\u{a0}"),
            (whitespace, "\u{b}"),
            (symbol, "!"),
            (symbol, "="),
            (literal, "2"),
        ],
    );
}

#[test]
fn scriptHeadersCannotIntroduceCommentsStringsOrDeclarations() {
    expect("#! let x=1", &[(comment, "#! let x=1")]);
    expect(
        "#!/*\nlet x=1\n//*/",
        &[
            (comment, "#!/*"),
            (whitespace, "\n"),
            (word, "let"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "="),
            (literal, "1"),
            (whitespace, "\n"),
            (comment, "//*/"),
        ],
    );
    expect(
        "\u{feff}#!\"\"\"\r\nlet x=1\r//\"\"\"",
        &[
            (unknown, "\u{feff}"),
            (comment, "#!\"\"\""),
            (whitespace, "\r\n"),
            (word, "let"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "="),
            (literal, "1"),
            (whitespace, "\r"),
            (comment, "//\"\"\""),
        ],
    );
    for (text, offset) in [
        (" #!x", 1),
        ("\n#!x", 1),
        ("   #!x", 3),
        ("x\r\n#!", 3),
        ("#!a\n#!b", 4),
    ] {
        error(text, &format!("Misplaced script header at byte {offset}"));
    }
}

#[test]
fn unsupportedIdentifiersFailBeforeTheirContentsCanHideSource() {
    for name in ["`case`", "`//`", "`/*`", "`\"\"\"`", "`unterminated"] {
        error(
            &format!("let {name}=1\nlet visible=2"),
            "Unsupported backtick identifier at byte 4",
        );
    }
    expect(
        "// `\n\"`//`\"",
        &[(comment, "// `"), (whitespace, "\n"), (literal, "\"`//`\"")],
    );
}

#[test]
fn aCommentImmediatelyAfterAnOperatorOwnsItsOpeningSlash() {
    expect(
        "*// a\n2",
        &[
            (symbol, "*"),
            (comment, "// a"),
            (whitespace, "\n"),
            (literal, "2"),
        ],
    );
    expect(
        "*/**/2",
        &[(symbol, "*"), (comment, "/**/"), (literal, "2")],
    );
    expect(
        "+*/*a*/2",
        &[(symbol, "+*"), (comment, "/*a*/"), (literal, "2")],
    );
    expect(
        "**// x\r2",
        &[
            (symbol, "**"),
            (comment, "// x"),
            (whitespace, "\r"),
            (literal, "2"),
        ],
    );
    error("*/x", "Unexpected comment terminator at byte 0");
    error("*/**", "Unterminated block comment at byte 1");
}

#[test]
fn scannerPreservesEarlierBytesForTheFirstAmbiguousFragment() {
    for (prefix, offset) in [("", 0), ("/*π*/", 6), ("//💡\r\n", 8)] {
        for count in 0..=64 {
            let base = format!("{}{}", prefix, " ".repeat(count));
            let source = format!("{base}/*");
            let error = Lexer.scan(&source).unwrap_err();
            assert_eq!(error.offset, offset + count);
            assert_eq!(
                error.reason,
                format!("Unterminated block comment at byte {}", offset + count)
            );
            assert_eq!(Lexer.tokens(&source).unwrap_err(), error.reason);
            assert!(Lexer.scan(&format!("{base}/**/")).is_ok());
        }
    }
}

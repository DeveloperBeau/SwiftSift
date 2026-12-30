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

#[test]
fn dollarNamesStayWholeWithoutSwallowingOperatorsOrSeparators() {
    for name in [
        "$0",
        "$17",
        "$0001",
        "$0name",
        "$value",
        "$_extra",
        "$π",
        "$💡",
        "$$2",
        "π$7a",
        "name$",
        "a$b",
        "a$\u{301}",
        "$\u{301}",
        "$0$1",
    ] {
        expect(name, &[(word, name)]);
    }
    expect("$", &[(unknown, "$")]);
    expect("$+1", &[(unknown, "$"), (symbol, "+"), (literal, "1")]);
    expect(
        "π$?.$2!",
        &[
            (word, "π$"),
            (symbol, "?"),
            (symbol, "."),
            (word, "$2"),
            (symbol, "!"),
        ],
    );
    expect(
        "$0.1.2",
        &[
            (word, "$0"),
            (symbol, "."),
            (literal, "1"),
            (symbol, "."),
            (literal, "2"),
        ],
    );
    expect(
        "$0+$1// $2",
        &[
            (word, "$0"),
            (symbol, "+"),
            (word, "$1"),
            (comment, "// $2"),
        ],
    );
    expect(
        "\"$0\" $0",
        &[(literal, "\"$0\""), (whitespace, " "), (word, "$0")],
    );
}

#[test]
fn aDirectiveKeywordStaysWholeButAPoundMacroHasItsOwnName() {
    for directive in [
        "#if",
        "#elseif",
        "#else",
        "#endif",
        "#available",
        "#unavailable",
        "#sourceLocation",
    ] {
        expect(directive, &[(symbol, directive)]);
    }
    for name in [
        "ifx",
        "if_",
        "sourceLocationInfo",
        "availableiOS",
        "file",
        "fileID",
        "filePath",
        "line",
        "column",
        "function",
        "selector",
        "_hasSymbol",
        "Preview",
        "expect",
        "error",
        "warning",
        "π",
        "macro3",
    ] {
        expect(&format!("#{name}"), &[(symbol, "#"), (word, name)]);
    }
    expect("#if0", &[(symbol, "#if"), (literal, "0")]);
    expect("#ifπ", &[(symbol, "#if"), (word, "π")]);
    expect("#if$flag", &[(symbol, "#if"), (word, "$flag")]);
    expect(
        "#if DEBUG\n#file\n#endif",
        &[
            (symbol, "#if"),
            (whitespace, " "),
            (word, "DEBUG"),
            (whitespace, "\n"),
            (symbol, "#"),
            (word, "file"),
            (whitespace, "\n"),
            (symbol, "#endif"),
        ],
    );
    expect(
        "#\"#if\"#// #file",
        &[(literal, "#\"#if\"#"), (comment, "// #file")],
    );
    expect("##file", &[(unknown, "##"), (word, "file")]);
    expect("#2", &[(unknown, "#"), (literal, "2")]);
    error("#/foo/#", "Unsupported regex delimiter at byte 0");
}

#[test]
fn decimalFractionsAndExponentsStopBeforeMemberAccessAndRanges() {
    for value in [
        "0",
        "10",
        "1_2_",
        "0.0",
        "0.123",
        "1.2_3",
        "4e3",
        "4E3",
        "1e-15",
        "9e+10",
        "123_456.0_1e-8",
        "1E2_3",
    ] {
        expect(value, &[(literal, value)]);
    }
    for (source, whole, member) in [
        ("1.0.description", "1.0", "description"),
        ("1.e2", "1", "e2"),
        ("3._5", "3", "_5"),
        ("1.数", "1", "数"),
    ] {
        expect(source, &[(literal, whole), (symbol, "."), (word, member)]);
    }
    expect("0.1.2", &[(literal, "0.1"), (symbol, "."), (literal, "2")]);
    expect(
        "1...2.5",
        &[(literal, "1"), (symbol, "..."), (literal, "2.5")],
    );
    expect(
        "1.1..<1.2",
        &[(literal, "1.1"), (symbol, "..<"), (literal, "1.2")],
    );
    expect(
        "1e+π",
        &[(literal, "1"), (word, "e"), (symbol, "+"), (word, "π")],
    );
    expect("1E-", &[(literal, "1"), (word, "E"), (symbol, "-")]);
    expect("1e_3", &[(literal, "1"), (word, "e_3")]);
    expect("1e", &[(literal, "1"), (word, "e")]);
    expect("1.", &[(literal, "1"), (symbol, ".")]);
    expect(
        "1.0e2-3",
        &[(literal, "1.0e2"), (symbol, "-"), (literal, "3")],
    );
}

#[test]
fn aPeriodAppliesToOneMemberIndexAcrossTrivia() {
    expect(
        "tuple.0.1.2",
        &[
            (word, "tuple"),
            (symbol, "."),
            (literal, "0"),
            (symbol, "."),
            (literal, "1"),
            (symbol, "."),
            (literal, "2"),
        ],
    );
    expect(
        "t. /*a*/1.2,3.4",
        &[
            (word, "t"),
            (symbol, "."),
            (whitespace, " "),
            (comment, "/*a*/"),
            (literal, "1"),
            (symbol, "."),
            (literal, "2"),
            (symbol, ","),
            (literal, "3.4"),
        ],
    );
    expect(
        "t. 1.2",
        &[
            (word, "t"),
            (symbol, "."),
            (whitespace, " "),
            (literal, "1"),
            (symbol, "."),
            (literal, "2"),
        ],
    );
    expect(
        "t./*a*/1.2",
        &[
            (word, "t"),
            (symbol, "."),
            (comment, "/*a*/"),
            (literal, "1"),
            (symbol, "."),
            (literal, "2"),
        ],
    );
    expect(
        "tuple.0+1.2",
        &[
            (word, "tuple"),
            (symbol, "."),
            (literal, "0"),
            (symbol, "+"),
            (literal, "1.2"),
        ],
    );
    expect("0.5", &[(literal, "0.5")]);
}

#[test]
fn radixLiteralsKeepTheirDigitsWithoutConsumingTheNextMember() {
    for value in [
        "0b0",
        "0b101_011",
        "0o0",
        "0o755",
        "0o7_6_5",
        "0x0",
        "0xF",
        "0xabc_DEF",
        "0x1p4",
        "0x1P-2",
        "0xA.BCp+2",
        "0x1.0_3P1_0",
        "0x0.99eP5",
    ] {
        expect(value, &[(literal, value)]);
    }
    for (value, field) in [
        ("0x1", "description"),
        ("0xfeed", "prefix"),
        ("0x1", "Foo"),
        ("0x1", "p2"),
        ("0x1", "aπ"),
        ("0b1", "count"),
        ("0o6", "bytes"),
    ] {
        expect(
            &format!("{value}.{field}"),
            &[(literal, value), (symbol, "."), (word, field)],
        );
    }
    expect(
        "0xA...0xB",
        &[(literal, "0xA"), (symbol, "..."), (literal, "0xB")],
    );
    expect(
        "0b101.0",
        &[(literal, "0b101"), (symbol, "."), (literal, "0")],
    );
    expect(
        "0o755.1",
        &[(literal, "0o755"), (symbol, "."), (literal, "1")],
    );
    expect("0x1.2", &[(literal, "0x1"), (symbol, "."), (literal, "2")]);
    expect("0xF.Ep", &[(literal, "0xF"), (symbol, "."), (word, "Ep")]);
    for suffix in ["b", "o", "x", "b2", "o8", "xG", "x_1", "b_0", "o_1"] {
        expect(&format!("0{suffix}"), &[(literal, "0"), (word, suffix)]);
    }
    expect("0b102", &[(literal, "0b10"), (literal, "2")]);
    expect("0o78", &[(literal, "0o7"), (literal, "8")]);
    expect(
        "0x.1p3",
        &[
            (literal, "0"),
            (word, "x"),
            (symbol, "."),
            (literal, "1"),
            (word, "p3"),
        ],
    );
    expect("0xABz", &[(literal, "0xAB"), (word, "z")]);
}

#[test]
fn availabilityVersionsSeparateComponentsOnlyWithinTheArguments() {
    for name in [
        "available",
        "backDeployed",
        "_spi_available",
        "_backDeploy",
        "_originallyDefinedIn",
    ] {
        expect(
            &format!("@{name}(iOS 13.2.1) 3.5"),
            &[
                (symbol, "@"),
                (word, name),
                (symbol, "("),
                (word, "iOS"),
                (whitespace, " "),
                (literal, "13"),
                (symbol, "."),
                (literal, "2"),
                (symbol, "."),
                (literal, "1"),
                (symbol, ")"),
                (whitespace, " "),
                (literal, "3.5"),
            ],
        );
    }
    for directive in ["#available", "#unavailable"] {
        expect(
            &format!("{directive} /*gap*/ (iOS 14.0, tvOS 15.1) 1.2"),
            &[
                (symbol, directive),
                (whitespace, " "),
                (comment, "/*gap*/"),
                (whitespace, " "),
                (symbol, "("),
                (word, "iOS"),
                (whitespace, " "),
                (literal, "14"),
                (symbol, "."),
                (literal, "0"),
                (symbol, ","),
                (whitespace, " "),
                (word, "tvOS"),
                (whitespace, " "),
                (literal, "15"),
                (symbol, "."),
                (literal, "1"),
                (symbol, ")"),
                (whitespace, " "),
                (literal, "1.2"),
            ],
        );
    }
    expect(
        "@available(macOS, introduced: 10.12, message: \"3.4)\", deprecated: 12.0)",
        &[
            (symbol, "@"),
            (word, "available"),
            (symbol, "("),
            (word, "macOS"),
            (symbol, ","),
            (whitespace, " "),
            (word, "introduced"),
            (symbol, ":"),
            (whitespace, " "),
            (literal, "10"),
            (symbol, "."),
            (literal, "12"),
            (symbol, ","),
            (whitespace, " "),
            (word, "message"),
            (symbol, ":"),
            (whitespace, " "),
            (literal, "\"3.4)\""),
            (symbol, ","),
            (whitespace, " "),
            (word, "deprecated"),
            (symbol, ":"),
            (whitespace, " "),
            (literal, "12"),
            (symbol, "."),
            (literal, "0"),
            (symbol, ")"),
        ],
    );
    expect(
        "available(1.2)",
        &[
            (word, "available"),
            (symbol, "("),
            (literal, "1.2"),
            (symbol, ")"),
        ],
    );
    expect(
        "@Outer.available(1.2)",
        &[
            (symbol, "@"),
            (word, "Outer"),
            (symbol, "."),
            (word, "available"),
            (symbol, "("),
            (literal, "1.2"),
            (symbol, ")"),
        ],
    );
    expect(
        "#if swift(>=5.9)",
        &[
            (symbol, "#if"),
            (whitespace, " "),
            (word, "swift"),
            (symbol, "("),
            (symbol, ">="),
            (literal, "5.9"),
            (symbol, ")"),
        ],
    );
    expect(
        "@available x(1.2)",
        &[
            (symbol, "@"),
            (word, "available"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "("),
            (literal, "1.2"),
            (symbol, ")"),
        ],
    );
    for end in ["(", ")", "{", "}", ";"] {
        expect(
            &format!("#available(iOS 14.0{end}1.2"),
            &[
                (symbol, "#available"),
                (symbol, "("),
                (word, "iOS"),
                (whitespace, " "),
                (literal, "14"),
                (symbol, "."),
                (literal, "0"),
                (symbol, end),
                (literal, "1.2"),
            ],
        );
    }
}

#[test]
fn specializationVersionListsStartOnlyAtTheTopLevelAvailabilityLabel() {
    for (source, expected) in [
        (
            "@_specialize(availability: macOS 10.12, *; where T == Int) f(1.2)",
            vec!["10", "12", "1.2"],
        ),
        (
            "@_specialize(target: g(param:), availability: iOS 13.2, macOS 10.15, *; where T == Int)",
            vec!["13", "2", "10", "15"],
        ),
        (
            "@_specialize(availability: iOS 16.2, *; availability: macOS 14.3, *; where T == String)",
            vec!["16", "2", "14", "3"],
        ),
        (
            "@_specialize(availability: iOS 14.0; where T == Int) func f() { let x = 2.5 }",
            vec!["14", "0", "2.5"],
        ),
        (
            "@_specialize(target: f(availability:), where T == Int) g(availability: 4.5)",
            vec!["4.5"],
        ),
        ("@_specialize(availability 4.5)", vec!["4.5"]),
        ("@_specialize(availability iOS 4.5)", vec!["4.5"]),
        (
            "@_specialize(target: availability(_:), availability: iOS 14.2, *; where T == Int)",
            vec!["14", "2"],
        ),
        (
            "@_specialize(target: availability, availability: iOS 14.2, *)",
            vec!["14", "2"],
        ),
        (
            "@_specialize(spi: availability, availability: macOS 13.4, *; where T == Capable)",
            vec!["13", "4"],
        ),
        (
            "@_specialize(target: availability(availability: 4.5), availability: iOS 14.2, *)",
            vec!["4.5", "14", "2"],
        ),
        (
            "@_specialize(availability) f(availability: 4.5)",
            vec!["4.5"],
        ),
        (
            "@_specialize(target: f(availability: 4.5), availability: iOS 14.2, *)",
            vec!["4.5", "14", "2"],
        ),
        (
            "@_specialize(availability: iOS 14.2; nested: 4.5)",
            vec!["14", "2", "4.5"],
        ),
        (
            "@_specialize(availability: macOS 10.5) + 1.6",
            vec!["10", "5", "1.6"],
        ),
        (
            "@_specialize(availability: macOS 10.5 { 1.6",
            vec!["10", "5", "1.6"],
        ),
        (
            "@_specialize(availability: macOS 10.5 } 1.6",
            vec!["10", "5", "1.6"],
        ),
        (
            "@_specialize(availability: macOS 10.5 ( 1.6",
            vec!["10", "5", "1.6"],
        ),
        ("@_specialize(target: f { availability: 1.2", vec!["1.2"]),
        ("@_specialize(target: f } availability: 1.2", vec!["1.2"]),
        (
            "@_specialize(target: f(x { ) availability: 1.2",
            vec!["1.2"],
        ),
        (
            "@_specialize(target: f(x } ) availability: 1.2",
            vec!["1.2"],
        ),
        ("@MyAttribute(availability: 1.2)", vec!["1.2"]),
        ("_specialize(availability: 1.2)", vec!["1.2"]),
        (
            "@_specialize(where T == Int) @available(iOS 14.0, *)",
            vec!["14", "0"],
        ),
        ("@_specialize(where T == Int) t.0.1", vec!["0", "1"]),
        ("@_specialize() [availability: 1.2]", vec!["1.2"]),
        (
            "@_specialize(availability) [availability: 1.2]",
            vec!["1.2"],
        ),
        ("@_specialize() f(availability: 1.2)", vec!["1.2"]),
    ] {
        let tokens = Lexer.tokens(source).unwrap();
        let numbers: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind == literal)
            .map(|token| token.span.text(source).unwrap())
            .collect();
        assert_eq!(numbers, expected, "{source}");
    }
}

#[test]
fn nestedSpecializationTargetsCannotEndTheOuterArgumentList() {
    for count in [1, 2, 3, 16, 128, 4096] {
        let target = format!("{}label:{}", "(".repeat(count), ")".repeat(count));
        let source = format!(
            "@_specialize(target: f{target}, availability: iOS 14.2, *; where T == Int) 3.5"
        );
        let tokens = Lexer.tokens(&source).unwrap();
        let numbers: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind == literal)
            .map(|token| token.span.text(&source).unwrap())
            .collect();
        assert_eq!(numbers, ["14", "2", "3.5"]);
    }
}

#[test]
fn compilerChecksRetainTheFirstDecimalOfAVersionArgument() {
    for label in ["_version", "_underlyingVersion", "version"] {
        let source = format!("#if canImport(Module, {label}: 5.9.1)\n#endif");
        let tokens = Lexer.tokens(&source).unwrap();
        let components: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind == literal || token.span.text(&source) == Some("."))
            .map(|token| token.span.text(&source).unwrap())
            .collect();
        assert_eq!(components, ["5.9", ".", "1"], "{source}");
    }
}

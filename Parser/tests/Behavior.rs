//! Hand-written tokens exercise the grammar independently of the scanner.
mod Support;

use Entities::{Span, Statement, Token, TokenKind, TokenKind::*};
use Parser::Parser;
use Support::parse;

#[test]
fn gapsOverlapsEmptyAndForeignSpansRejectTheEntireStream() {
    let token = |start, end| Token {
        kind: whitespace,
        span: Span::new("    ", start, end).unwrap(),
    };
    for (text, tokens, reason) in [
        ("  ", vec![token(1, 2)], "Invalid token range at byte 0"),
        (
            "  ",
            vec![token(0, 1), token(0, 2)],
            "Invalid token range at byte 1",
        ),
        ("", vec![token(0, 0)], "Invalid token range at byte 0"),
        ("é", vec![token(0, 1)], "Invalid token range at byte 0"),
        ("  ", vec![token(0, 3)], "Invalid token range at byte 0"),
        ("  ", vec![token(0, 1)], "Incomplete token stream at byte 1"),
        (" ", vec![], "Incomplete token stream at byte 0"),
    ] {
        assert_eq!(Parser.statements(text, &tokens).unwrap_err(), reason);
        assert_eq!(Parser.statements("  ", &[token(0, 2)]).unwrap(), []);
    }
    assert_eq!(Parser.statements("", &[]).unwrap(), []);
}

fn binding(
    name: &str,
    left: &str,
    sign: &str,
    right: &str,
    value: (TokenKind, &str),
) -> Result<Vec<Statement>, String> {
    let gap = |text: &str| {
        if text.contains('/') {
            comment
        } else {
            whitespace
        }
    };
    let mut line = vec![(word, "let"), (whitespace, " "), (word, name)];
    if !left.is_empty() {
        line.push((gap(left), left));
    }
    line.push((symbol, sign));
    if !right.is_empty() {
        line.push((gap(right), right));
    }
    line.push(value);
    parse(&line)
}

#[test]
fn onlyBalancedWhitespaceAndAnAssignmentReachTheBindingRange() {
    for (left, sign, right) in [
        (" ", "=", ""),
        ("", "=", "\t"),
        ("/**/", "=", " "),
        (" ", "=", "/*x*/"),
        ("", "==", ""),
        ("", "!=", ""),
        ("", "=", "/*x*/"),
        ("", "=-", ""),
        ("", "+=", ""),
        ("", "?=", ""),
        ("", "⊕=", ""),
    ] {
        assert_eq!(
            binding("x", left, sign, right, (literal, "1")).unwrap_err(),
            "Unsupported or malformed statement at byte 0"
        );
        let good = binding("x", "\t", "=", "  ", (literal, "1")).unwrap();
        let [Statement::binding { separator }] = good.as_slice() else {
            panic!("expected one binding")
        };
        assert_eq!((separator.span().start(), separator.span().end()), (5, 9));
    }
}

#[test]
fn reservedNamesAreRejectedInBothDeclarationPositions() {
    for name in [
        "associatedtype",
        "class",
        "deinit",
        "enum",
        "extension",
        "fileprivate",
        "func",
        "import",
        "init",
        "inout",
        "internal",
        "let",
        "operator",
        "private",
        "precedencegroup",
        "protocol",
        "public",
        "rethrows",
        "static",
        "struct",
        "subscript",
        "typealias",
        "var",
        "break",
        "case",
        "catch",
        "continue",
        "default",
        "defer",
        "do",
        "else",
        "fallthrough",
        "for",
        "guard",
        "if",
        "in",
        "repeat",
        "return",
        "switch",
        "where",
        "while",
        "as",
        "Any",
        "false",
        "is",
        "nil",
        "self",
        "Self",
        "super",
        "throw",
        "throws",
        "true",
        "try",
    ] {
        assert!(
            binding(name, "", "=", "", (literal, "1")).is_err(),
            "{name}"
        );
        assert!(
            parse(&[(word, "import"), (whitespace, " "), (word, name)]).is_err(),
            "{name}"
        );
    }
    for name in ["_", "actor", "café", "💡", "x2", "swift"] {
        assert_eq!(binding(name, "", "=", "", (literal, "1")).unwrap().len(), 1);
    }
    for name in ["_", "2x", "a.b", "x=y", "a b"] {
        assert!(
            parse(&[(word, "import"), (whitespace, " "), (word, name)]).is_err(),
            "{name}"
        );
    }
    assert!(parse(&[(word, "import"), (word, "Glued")]).is_err());
    assert!(
        parse(&[
            (word, "let"),
            (word, "Glued"),
            (symbol, "="),
            (literal, "1")
        ])
        .is_err()
    );
}

#[test]
fn valuesRejectExpressionsControlBytesAndInvalidShapes() {
    for bad in [
        (word, "nil"),
        (word, "banana"),
        (literal, "0x1"),
        (literal, "1.0"),
        (literal, "\"x\t\""),
        (literal, "\"bad"),
        (literal, "#\"bad\""),
        (literal, "\"\"\"a\"\"\""),
        (literal, "\"\"\"\na\n\"\"\""),
        (literal, "\"a\r\""),
        (symbol, "1"),
        (literal, "/abc/"),
    ] {
        assert!(binding("a", "", "=", "", bad).is_err(), "{bad:?}");
    }
    for good in [
        (literal, "1_000"),
        (literal, "\"false\""),
        (literal, "#\"x=y\"#"),
        (literal, "#\"\"\"#"),
        (word, "true"),
        (word, "false"),
    ] {
        assert_eq!(binding("a", "", "=", "", good).unwrap().len(), 1);
    }
    assert!(
        parse(&[
            (word, "let"),
            (whitespace, " "),
            (word, "x"),
            (symbol, "="),
            (literal, "1"),
            (symbol, "+")
        ])
        .is_err()
    );
    assert!(
        parse(&[
            (word, "var"),
            (whitespace, " "),
            (word, "a"),
            (word, "="),
            (literal, "1")
        ])
        .is_err()
    );
}

#[test]
fn triviaCannotConcealInvalidBytesOrUnknownSource() {
    for bad in [
        (unknown, "@"),
        (whitespace, "x"),
        (whitespace, "\u{b}"),
        (whitespace, "\u{c}"),
        (comment, "/**"),
        (comment, "/*/"),
        (comment, "//x\nlet hidden=1"),
        (comment, "x"),
        (comment, "/*a\0*/"),
    ] {
        assert!(parse(&[bad]).is_err(), "{bad:?}");
    }
    assert_eq!(
        parse(&[(comment, "//\0")]).unwrap_err(),
        "Null byte in token at byte 0"
    );
    assert_eq!(
        parse(&[(unknown, "\u{feff}"), (whitespace, "\r\n")]).unwrap(),
        []
    );
    assert_eq!(
        parse(&[(whitespace, "\r\n"), (unknown, "\u{feff}")]).unwrap_err(),
        "Unsupported token at byte 2"
    );
}

#[test]
fn directivesRequireCompleteOrderedBranchesAndOneSupportedCondition() {
    let start = [
        (symbol, "#if"),
        (whitespace, " "),
        (word, "DEBUG"),
        (whitespace, "\n"),
    ];
    let middle = [
        (symbol, "#elseif"),
        (whitespace, " "),
        (word, "TEST"),
        (whitespace, "\n"),
    ];
    let other = [(symbol, "#else"), (whitespace, "\n")];
    let end = [(symbol, "#endif"), (whitespace, "\n")];
    assert_eq!(parse(&start).unwrap_err(), "Missing #endif");
    for invalid in [
        middle.to_vec(),
        other.to_vec(),
        end.to_vec(),
        [&start[..], &other, &other, &end].concat(),
        [&start[..], &other, &middle, &end].concat(),
        [&start[..], &end, &end].concat(),
        [&start[..], &start, &end].concat(),
        vec![(symbol, "#if")],
        vec![(symbol, "#elseif")],
    ] {
        assert!(parse(&invalid).is_err(), "{invalid:?}");
        assert_eq!(
            parse(&[&start[..], &middle, &middle, &other, &end].concat()).unwrap(),
            [Statement::boundary]
        );
    }
    assert!(
        parse(&[
            (symbol, "#if"),
            (word, "DEBUG"),
            (whitespace, "\n"),
            (symbol, "#endif")
        ])
        .is_err()
    );
    for flag in ["await", "class", "_", "π"] {
        let mut program = [&start[..], &end].concat();
        program[2] = (word, flag);
        assert!(parse(&program).is_err(), "{flag}");
    }
    for flag in ["DEBUG", "false", "true"] {
        let mut program = [&start[..], &end].concat();
        program[2] = (word, flag);
        assert_eq!(parse(&program).unwrap(), [Statement::boundary]);
    }
}

#[test]
fn contextualOperatorsCannotMasqueradeAsSimpleAssignments() {
    for unsupported in [
        vec![
            (symbol, ":"),
            (word, "Array"),
            (symbol, "<"),
            (word, "Int"),
            (symbol, ">="),
            (symbol, "["),
            (literal, "1"),
            (symbol, "]"),
        ],
        vec![
            (symbol, "="),
            (unknown, "\\"),
            (symbol, ".?."),
            (word, "value"),
        ],
        vec![(symbol, "="), (symbol, "/"), (word, "x"), (symbol, "/")],
        vec![
            (symbol, "="),
            (word, "x"),
            (symbol, "!"),
            (symbol, "="),
            (literal, "2"),
        ],
        vec![
            (symbol, "="),
            (literal, "1"),
            (symbol, "=="),
            (literal, "1"),
        ],
        vec![(symbol, "="), (literal, "1"), (symbol, "⊕"), (literal, "1")],
        vec![(symbol, ">?="), (word, "nil")],
        vec![(symbol, "="), (word, "x")],
        vec![(symbol, "="), (symbol, "#function")],
    ] {
        let mut parts = vec![(word, "let"), (whitespace, " "), (word, "x")];
        parts.extend_from_slice(&unsupported);
        assert!(parse(&parts).is_err(), "{parts:?}");
        assert!(binding("x", "", "=", "", (literal, "2")).is_ok());
    }
}

#[test]
fn onlyAnInitialScriptHeaderIsTrivia() {
    let items = [
        (comment, "#!/* let x=1"),
        (whitespace, "\r\n"),
        (word, "let"),
        (whitespace, " "),
        (word, "y"),
        (symbol, "="),
        (literal, "1"),
    ];
    assert_eq!(parse(&items).unwrap().len(), 1);
    assert!(parse(&[(unknown, "\u{feff}"), (comment, "#!let x=1")]).is_err());
    assert!(parse(&[(whitespace, " "), (comment, "#!let x=1")]).is_err());
    assert!(parse(&[(comment, "#!ignored\nlet hidden=2")]).is_err());
}

#[test]
fn structuralFailuresPreserveTheValidatedPrefixAndLegacyExplanation() {
    let source = "é";
    let error = Parser.parse(source, &[]).unwrap_err();
    assert_eq!(error.offset, 0);
    assert_eq!(error.reason, "Incomplete token stream at byte 0");
    let source = "\timport";
    let tokens = [
        Token {
            kind: whitespace,
            span: Span::new(source, 0, 1).unwrap(),
        },
        Token {
            kind: word,
            span: Span::new(source, 1, 7).unwrap(),
        },
    ];
    let error = Parser.parse(source, &tokens).unwrap_err();
    assert_eq!(error.offset, 1);
    assert_eq!(error.reason, "Unsupported or malformed statement at byte 1");
    assert_eq!(
        Parser.statements(source, &tokens).unwrap_err(),
        error.reason
    );
}

#[test]
fn rejectedTokenStreamsRetainTheValidatedPrefixOffset() {
    let source = "ab";
    let first = Token {
        kind: word,
        span: Span::new(source, 0, 1).unwrap(),
    };
    let second = Token {
        kind: word,
        span: Span::new(source, 1, 2).unwrap(),
    };
    for (stream, offset, reason) in [
        (vec![first, first], 1, "Invalid token range at byte 1"),
        (vec![first], 1, "Incomplete token stream at byte 1"),
        (vec![second], 0, "Invalid token range at byte 0"),
    ] {
        let failure = Parser.parse(source, &stream).unwrap_err();
        assert_eq!(failure.offset, offset);
        assert_eq!(failure.reason, reason);
    }
    let nul = Token {
        kind: whitespace,
        span: Span::new("a\0", 1, 2).unwrap(),
    };
    let failure = Parser.parse("a\0", &[first, nul]).unwrap_err();
    assert_eq!(failure.offset, 1);
    assert_eq!(failure.reason, "Null byte in token at byte 1");
}

//! Each family keeps its own names and diagnostic spelling.
use Entities::BoundaryRule::{self, *};

#[test]
fn qualifiedNamesPreserveTheirFamilyTitlesAndIdentifiers() {
    assert_eq!(
        BoundaryRule::All,
        [
            leadingWhitespace,
            trailingNewline,
            linebreakAtEndOfFile,
            linebreaks
        ]
    );
    for (name, rule, identifier, title) in [
        (
            "lint/leadingWhitespace",
            leadingWhitespace,
            "leading_whitespace",
            Some("Leading Whitespace"),
        ),
        (
            "lint/trailingNewline",
            trailingNewline,
            "trailing_newline",
            Some("Trailing Newline"),
        ),
        (
            "format/linebreakAtEndOfFile",
            linebreakAtEndOfFile,
            "linebreakAtEndOfFile",
            None,
        ),
        ("format/linebreaks", linebreaks, "linebreaks", None),
    ] {
        assert_eq!(BoundaryRule::named(name), Some(rule));
        assert_eq!(rule.qualifiedName(), name);
        assert_eq!(rule.identifier(), identifier);
        assert_eq!(rule.title(), title);
        for cut in 0..name.len() {
            let mut shortened = name.to_owned();
            shortened.remove(cut);
            for fragment in [&name[..cut], &name[cut + 1..], &shortened] {
                assert_eq!(BoundaryRule::named(fragment), None, "{fragment:?}");
                assert_eq!(BoundaryRule::named(name), Some(rule));
            }
        }
        for index in 0..=name.len() {
            for inserted in ["/", " ", "\0", "é", "Z"] {
                let mut invalid = name.to_string();
                invalid.insert_str(index, inserted);
                assert_eq!(BoundaryRule::named(&invalid), None, "{invalid:?}");
                assert_eq!(BoundaryRule::named(name), Some(rule));
            }
        }
        let local = name.split_once('/').unwrap().1;
        let other = if title.is_some() { "format" } else { "lint" };
        for spelling in [
            local,
            identifier,
            &format!("{other}/{local}"),
            &name.to_uppercase(),
        ] {
            assert_eq!(BoundaryRule::named(spelling), None, "{spelling}");
        }
    }
}

#[test]
fn tokenValidationAcceptsOnlyContiguousNonemptyRangesAndPlainWhitespace() {
    use Entities::{Span, Token, TokenKind::*};
    let source = "\u{feff}π\r\na";
    let token = |kind, start, end| Token {
        kind,
        span: Span::new(source, start, end).unwrap(),
    };
    let valid = [
        token(unknown, 0, 3),
        token(word, 3, 5),
        token(whitespace, 5, 7),
        token(word, 7, 8),
    ];
    for (index, value) in [
        (0, token(unknown, 0, 0)),
        (1, token(whitespace, 3, 5)),
        (1, token(word, 3, 7)),
        (2, token(whitespace, 6, 7)),
        (3, token(word, 7, 7)),
    ] {
        let mut invalid = valid;
        invalid[index] = value;
        assert_eq!(
            Token::validate(source, &invalid),
            Err("Invalid token stream".into())
        );
        assert_eq!(Token::validate(source, &valid), Ok(()));
    }
    assert_eq!(Token::validate("", &[]), Ok(()));
    assert_eq!(
        Token::validate("x", &valid),
        Err("Invalid token range".into())
    );
    assert_eq!(
        Token::validate(source, &valid[..3]),
        Err("Incomplete token stream".into())
    );
    for byte in 0u8..=127 {
        let text = char::from(byte).to_string();
        let range = Token {
            kind: whitespace,
            span: Span::new(&text, 0, 1).unwrap(),
        };
        assert_eq!(
            Token::validate(&text, &[range]).is_ok(),
            matches!(byte, 9 | 10 | 13 | 32),
            "{byte}"
        );
    }
}

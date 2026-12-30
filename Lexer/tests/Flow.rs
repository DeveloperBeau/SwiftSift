//! Lossless transfer from Swift source to entity spans.
use Entities::TokenKind;
use Lexer::Lexer;

#[test]
fn tokenSpansRebuildOriginalBytesAcrossIndependentRuns() {
    let source = "\u{feff}let café=1\r\n// 💡";
    let result = Lexer.tokens(source).unwrap();
    assert!(Lexer.tokens("/*").is_err());
    assert_eq!(Lexer.tokens("var").unwrap().len(), 1);
    let ranges: Vec<_> = result
        .iter()
        .map(|token| (token.span.start(), token.span.end()))
        .collect();
    assert_eq!(
        ranges,
        [
            (0, 3),
            (3, 6),
            (6, 7),
            (7, 12),
            (12, 13),
            (13, 14),
            (14, 16),
            (16, 23)
        ]
    );
    let restored: String = result
        .iter()
        .map(|token| token.span.text(source).unwrap())
        .collect();
    assert_eq!(
        restored.as_bytes(),
        b"\xef\xbb\xbflet caf\xc3\xa9=1\r\n// \xf0\x9f\x92\xa1"
    );
}

#[test]
fn generatedNestedCommentsNeverExposeInnerBindings() {
    for depth in [1, 2, 3, 16, 128, 4096] {
        let body = format!("{}let x=1{}", "/*".repeat(depth), "*/".repeat(depth));
        let source = format!("{body}var");
        let tokens = Lexer.tokens(&source).unwrap();
        assert_eq!(tokens.len(), 2, "{depth}");
        assert_eq!(tokens[0].kind, TokenKind::comment);
        assert_eq!(tokens[0].span.end(), 4 * depth + 7);
        assert_eq!(tokens[1].span.text(&source), Some("var"));
        assert_eq!(
            Lexer.tokens(&body[..body.len() - 2]),
            Err("Unterminated block comment at byte 0".into())
        );
    }
}

#[test]
fn generatedRawDelimitersNeedEveryClosingHash() {
    for width in 1..=64 {
        let hashes = "#".repeat(width);
        let source = format!("{hashes}\"é // \"{hashes}");
        let tokens = Lexer.tokens(&source).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::literal);
        assert_eq!(tokens[0].span.end(), 2 * width + 8);
        assert_eq!(
            Lexer.tokens(&source[..source.len() - 1]),
            Err("Unterminated string at byte 0".into())
        );
    }
}

#[test]
fn generatedMixedScalarsReconstructOrReturnADiagnostic() {
    let parts = [
        "a", "水", "=", "#", "\r\n", "/*", "*/", "\"", "💡", "5", "\u{301}", "//", " ", "\\", "\0",
        "⊕",
    ];
    let mut state = 73u32;
    for _ in 0..1024 {
        let mut source = String::new();
        for _ in 0..32 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            source.push_str(parts[(state >> 28) as usize]);
        }
        match Lexer.tokens(&source) {
            Ok(tokens) => {
                let mut position = 0;
                for token in tokens {
                    assert_eq!(token.span.start(), position);
                    assert!(token.span.end() > position);
                    assert!(token.span.text(&source).is_some());
                    position = token.span.end();
                }
                assert_eq!(position, source.len());
            }
            Err(message) => assert!(message.contains(" at byte ")),
        }
    }
}

#[test]
fn generatedPostfixChainsKeepEachMarkerAndTheFollowingOperatorSeparate() {
    for length in 1..=128 {
        let chain = "!?".repeat(length);
        for (gap, expectedCount) in [("", 2 * length + 3), (" ", 4), ("/**/", 4)] {
            let source = format!("水{gap}{chain}==0");
            let tokens = Lexer.tokens(&source).unwrap();
            assert_eq!(tokens.len(), expectedCount, "{source}");
            let operation = tokens[tokens.len() - 2];
            assert_eq!(operation.kind, TokenKind::symbol);
            if gap.is_empty() {
                for (index, token) in tokens[1..=2 * length].iter().enumerate() {
                    assert_eq!(token.kind, TokenKind::symbol);
                    assert_eq!(token.span.start(), 3 + index);
                    assert_eq!(token.span.end(), 4 + index);
                }
                assert_eq!(operation.span.text(&source), Some("=="));
            } else {
                assert_eq!(operation.span.start(), 3 + gap.len());
                assert_eq!(operation.span.end(), 5 + gap.len() + 2 * length);
            }
        }
    }
}

#[test]
fn generatedScriptHeadersCannotAffectTheNextLine() {
    for prefix in ["", "\u{feff}"] {
        for lineBreak in ["\r", "\n", "\r\n"] {
            for body in ["", "`", "/*", "\"\"\"", "//", "/*a*/", "let hidden=1", "#!"] {
                let source = format!("{prefix}#!{body}{lineBreak}let live=1");
                let tokens = Lexer.tokens(&source).unwrap();
                let names: Vec<_> = tokens
                    .iter()
                    .filter(|token| token.kind == TokenKind::word)
                    .map(|token| token.span.text(&source).unwrap())
                    .collect();
                assert_eq!(names, ["let", "live"]);
                let first = tokens[usize::from(!prefix.is_empty())];
                assert_eq!(first.kind, TokenKind::comment);
                assert_eq!(first.span.start(), prefix.len());
                assert_eq!(first.span.end(), prefix.len() + 2 + body.len());
            }
        }
    }
}

#[test]
fn generatedNumbersAndNamesKeepExactUTF8RangesAcrossComments() {
    for size in (1..=64).chain([1024, 65_536]) {
        let digits = "3".repeat(size);
        let fraction = format!("1.{digits}E-0");
        let name = format!("$π{digits}");
        let member = format!("t.{digits}.0");
        let source = format!("#log({name}, {fraction})/*💡*/{member}");
        let tokens = Lexer.tokens(&source).unwrap();
        let expected = [
            "#", "log", "(", &name, ",", " ", &fraction, ")", "/*💡*/", "t", ".", &digits, ".", "0",
        ];
        assert_eq!(tokens.len(), expected.len());
        let mut start = 0;
        for (token, spelling) in tokens.iter().zip(expected) {
            assert_eq!(token.span.start(), start);
            start += spelling.len();
            assert_eq!(token.span.end(), start);
            assert_eq!(token.span.text(&source), Some(spelling));
        }
        let failure = Lexer.scan(&format!("{source}/*"));
        assert_eq!(
            failure.err().map(|f| (f.offset, f.reason)),
            Some((start, format!("Unterminated block comment at byte {start}")))
        );
        assert_eq!(Lexer.tokens(&fraction).unwrap().len(), 1);
    }
}

#[test]
fn generatedRadixAndExponentSpellingsPreserveDelimitersAndSuffixes() {
    for count in 1..=64 {
        for (digits, prefix, marker) in [("F_1", "0x", "p"), ("5_3", "", "E")] {
            let run = digits.repeat(count);
            let spelling = format!("{prefix}3.{run}{marker}+{count}");
            let source = format!("{spelling}...$0");
            let tokens = Lexer.tokens(&source).unwrap();
            assert_eq!(tokens.len(), 3);
            assert_eq!(tokens[0].kind, TokenKind::literal);
            assert_eq!(tokens[0].span.text(&source), Some(spelling.as_str()));
            assert_eq!(tokens[1].span.text(&source), Some("..."));
            assert_eq!(tokens[2].span.text(&source), Some("$0"));
            let broken = format!("{prefix}3.{run}{marker}+#file");
            let tokens = Lexer.scan(&broken).unwrap();
            assert_eq!(
                tokens.last().and_then(|t| t.span.text(&broken)),
                Some("file")
            );
            assert_eq!(
                tokens[0].span.end(),
                if prefix.is_empty() { 2 + run.len() } else { 3 }
            );
        }
    }
}

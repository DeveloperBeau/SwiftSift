//! Boundary checks preserve exact bytes outside the selected gaps.
use Entities::{
    Analysis,
    BoundaryRule::{self, *},
    Edit, Finding, Span, Token, TokenKind,
};
use Rules::Rules;

fn checked(source: &str, rule: BoundaryRule, kind: TokenKind) -> Result<Analysis, String> {
    let tokens = if source.is_empty() {
        vec![]
    } else {
        vec![Token {
            kind,
            span: Span::new(source, 0, source.len()).unwrap(),
        }]
    };
    Rules.boundaryAnalysis(source, &tokens, rule)
}

fn expect(source: &str, rule: BoundaryRule, changes: &[(usize, usize, usize, &str)]) {
    let (identifier, reason) = match rule {
        leadingWhitespace => (
            "leading_whitespace",
            "Files should not contain leading whitespace",
        ),
        trailingNewline => (
            "trailing_newline",
            "Files should have a single trailing newline",
        ),
        linebreakAtEndOfFile => (
            "linebreakAtEndOfFile",
            "Add empty blank line at end of file.",
        ),
        linebreaks => (
            "linebreaks",
            "Use specified linebreak character for all linebreaks (CR, LF or CRLF).",
        ),
    };
    let mut expected = Analysis {
        findings: vec![],
        edits: vec![],
    };
    for &(at, from, to, replacement) in changes {
        expected.findings.push(Finding {
            ruleID: identifier.into(),
            span: Span::new(source, at, at).unwrap(),
            message: reason.into(),
        });
        expected.edits.push(Edit {
            ruleID: identifier.into(),
            span: Span::new(source, from, to).unwrap(),
            replacement: replacement.into(),
        });
    }
    assert_eq!(
        checked(source, rule, TokenKind::unknown),
        Ok(expected),
        "{rule:?} {source:?}"
    );
}

#[test]
fn leadingWhitespaceStopsAtTheFirstContentByteAndPreservesTheMark() {
    for (source, start, end) in [
        ("\n//\n", 0, 1),
        ("\u{feff}\r\n\r\n\tlet ok = 1\r\n", 3, 8),
        (" \tπ=1", 0, 2),
        ("\t\n\n  \n", 0, 6),
        ("\r\n", 0, 2),
        ("\r", 0, 1),
        (" ", 0, 1),
    ] {
        expect(source, leadingWhitespace, &[(start, start, end, "")]);
        for control in [
            "",
            "\n",
            "\u{feff}",
            "\u{feff}\n",
            "π\n  x",
            "//  \n",
            "let a=1 \n",
        ] {
            expect(control, leadingWhitespace, &[]);
        }
    }
    for source in [" \u{a0}x", "\u{2003}x", " \u{feff}x"] {
        assert_eq!(
            checked(source, leadingWhitespace, TokenKind::unknown),
            Err("Unsupported leading whitespace".into())
        );
    }
}

#[test]
fn trailingNewlineRetainsTheFirstCompleteBreakAndReportsTheLast() {
    for (source, at, from, to, replacement) in [
        ("let a = 0\n\n\n", 11, 10, 12, ""),
        ("let ok = 1\r\n\r\n", 12, 12, 14, ""),
        ("x\r\n\n\r", 4, 3, 5, ""),
        ("x\n\r\n", 2, 2, 4, ""),
        ("x\r\r\n", 2, 2, 4, ""),
        ("\n\n\n", 2, 1, 3, ""),
        ("\u{feff}💡", 7, 7, 7, "\n"),
        ("\t", 1, 1, 1, "\n"),
        ("a\r\nb", 4, 4, 4, "\n"),
    ] {
        expect(source, trailingNewline, &[(at, from, to, replacement)]);
        for control in [
            "",
            "\r\n",
            "\u{feff}",
            "a\r",
            "x\n \n",
            "let ok = 1\r\n",
            "a\r\nb\n",
        ] {
            expect(control, trailingNewline, &[]);
        }
    }
}

#[test]
fn missingFinalBreakUsesFrequencyThenLFThenCR() {
    for (source, point, replacement) in [
        ("x", 1, "\n"),
        ("// a  ", 6, "\n"),
        ("\u{feff}π", 5, "\n"),
        ("x\ry", 3, "\r"),
        ("x\r\ny", 4, "\r\n"),
        ("x\r\ny\nz", 6, "\n"),
        ("x\ny\rz", 5, "\n"),
        ("x\ry\r\nz", 6, "\r"),
        ("x\r\ny\rz\r\nt", 9, "\r\n"),
        ("x\ny\rz\rt", 7, "\r"),
    ] {
        expect(
            source,
            linebreakAtEndOfFile,
            &[(point, point, point, replacement)],
        );
        for control in [
            "", "\u{feff}", " \t", "\u{a0}", "x\n\t ", "x\r\n", "x\r", "x\n\n",
        ] {
            expect(control, linebreakAtEndOfFile, &[]);
        }
    }
}

#[test]
fn lineEndingOffsetsCountOriginalUTF8BytesAndCompletePairs() {
    for count in 0..=96 {
        let prefix = "💡".repeat(count);
        let offset = 4 * count;
        let source = format!("{prefix}\r\nπ\rx\n\r\r\n");
        expect(
            &source,
            linebreaks,
            &[
                (offset, offset, offset + 2, "\n"),
                (offset + 4, offset + 4, offset + 5, "\n"),
                (offset + 7, offset + 7, offset + 8, "\n"),
                (offset + 8, offset + 8, offset + 10, "\n"),
            ],
        );
        expect(&format!("{prefix}\nπ\nx\n\n\n"), linebreaks, &[]);
    }
}

#[test]
fn everyGeneratedPrefixEndsBeforeTheFirstNonWhitespaceScalar() {
    let bytes = b" \t\r\n";
    for mut seed in 0..1024 {
        let mut prefix = String::new();
        for _ in 0..5 {
            prefix.push(char::from(bytes[seed % 4]));
            seed /= 4;
        }
        expect(
            &format!("{prefix}中{prefix}"),
            leadingWhitespace,
            &[(0, 0, 5, "")],
        );
        expect(&format!("中{prefix}"), leadingWhitespace, &[]);
    }
}

#[test]
fn directivesBlockOnlyTheMatchingFamilyInCommentTokens() {
    for (rule, marker, other) in [
        (leadingWhitespace, "swiftlint:", "swiftformat:"),
        (trailingNewline, "swiftlint:", "swiftformat:"),
        (linebreaks, "swiftformat:", "swiftlint:"),
        (linebreakAtEndOfFile, "swiftformat:", "swiftlint:"),
    ] {
        let blocked = format!("/* {marker}disable all */");
        assert_eq!(
            checked(&blocked, rule, TokenKind::comment),
            Err("Unsupported rule directive in a comment".into())
        );
        assert!(checked(&format!("\"{marker}disable\""), rule, TokenKind::literal).is_ok());
        assert!(checked(&format!("// {other}disable"), rule, TokenKind::comment).is_ok());
        assert_eq!(
            Rules.boundaryAnalysis("x", &[], rule),
            Err("Incomplete token stream".into())
        );
        for source in ["\u{feff}\u{feff}x", "x\0", "x\u{b}", "x\u{c}"] {
            assert_eq!(
                checked(source, rule, TokenKind::unknown),
                Err("Unsupported source control character".into())
            );
        }
    }
}

#[test]
fn theFirstExcessChangeFailsWithoutReturningAPartialReport() {
    let source = "\r".repeat(65_537);
    assert_eq!(
        checked(&source, linebreaks, TokenKind::whitespace),
        Err("Too many file boundary changes".into())
    );
    let accepted = checked(&source[..65_536], linebreaks, TokenKind::whitespace).unwrap();
    assert_eq!(accepted.edits.len(), 65_536);
    assert_eq!(accepted.findings.len(), 65_536);
    assert_eq!(accepted.edits[65_535].span.start(), 65_535);
    expect("\n", linebreaks, &[]);
}

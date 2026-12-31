//! Public source value contracts.
use Entities::Span;

#[test]
fn spansRejectReversedOverflowAndSplitScalars() {
    for (start, end) in [
        (3, 1),
        (2, 3),
        (1, 2),
        (2, 2),
        (4, 4),
        (0, usize::MAX),
        (usize::MAX, usize::MAX),
    ] {
        assert_eq!(Span::new("aé", start, end), None, "{start}..{end}");
    }
    let span = Span::new("aé", 1, 3).unwrap();
    assert_eq!(span.start(), 1);
    assert_eq!(span.end(), 3);
    assert_eq!(span.text("aé"), Some("é"));
    assert_eq!(span.text("éa"), None);
    assert_eq!(span.text("ab"), None);
    assert_eq!(span.text("abcd"), Some("bc"));
}

#[test]
fn emptyRangesRepresentInsertionsAtEitherBoundary() {
    for (source, offset) in [("", 0), ("🦀", 0), ("🦀", 4)] {
        let span = Span::new(source, offset, offset).unwrap();
        assert_eq!(
            (span.start(), span.end(), span.text(source)),
            (offset, offset, Some(""))
        );
    }
}

#[test]
fn generatedBytePairsMatchIndependentScalarWidths() {
    let alphabet = [
        ("a", 1),
        ("é", 2),
        ("中", 3),
        ("🦀", 4),
        ("\u{301}", 2),
        ("\r", 1),
        ("\n", 1),
        ("\0", 1),
    ];
    for seed in 0..64 {
        let mut source = String::new();
        let mut points = vec![0];
        let mut width = 0;
        for step in 0..12 {
            let (part, bytes) = alphabet[(seed + step * (seed / 8 + 1)) % 8];
            source.push_str(part);
            width += bytes;
            points.push(width);
        }
        for start in 0..=width + 1 {
            for end in 0..=width + 1 {
                let expected = start <= end && points.contains(&start) && points.contains(&end);
                let span = Span::new(&source, start, end);
                assert_eq!(span.is_some(), expected, "{seed} {start}..{end}");
                if let Some(value) = span {
                    assert_eq!(
                        value.text(&source).unwrap().as_bytes(),
                        &source.as_bytes()[start..end]
                    );
                }
            }
        }
    }
}

#[test]
fn separatorsRequireExactlyOneSignAndHorizontalGapsOnBothSides() {
    use Entities::AssignmentSeparator;
    for (separator, expected) in [
        ("=", true),
        (" = ", true),
        (" \t=\t", true),
        ("  = \t ", true),
        ("", false),
        ("==", false),
        ("!=", false),
        (" = = ", false),
        (" == ", false),
        ("=>", false),
        ("\n= ", false),
        (" =\r", false),
        ("= ", false),
        ("\t=", false),
        ("\u{a0}=\u{a0}", false),
        ("/*a*/= ", false),
        (" =/**/", false),
    ] {
        let text = format!("é{separator}2");
        let range = Entities::Span::new(&text, 2, 2 + separator.len()).unwrap();
        let actual = AssignmentSeparator::new(&text, range);
        assert_eq!(actual.is_some(), expected, "{separator:?}");
        if let Some(item) = actual {
            assert_eq!(item.span().text(&text), Some(separator));
        }
    }
    let foreign = Entities::Span::new("x=2", 1, 2).unwrap();
    assert_eq!(AssignmentSeparator::new("é", foreign), None);
}

#[test]
fn oneAssignmentOwnsTheRuleIDAndSpaceSpelling() {
    use Entities::AssignmentSeparator;
    assert_eq!(AssignmentSeparator::Canonical, " = ");
    assert_eq!(AssignmentSeparator::RuleID, "assignmentSpacing");
    let range = Entities::Span::new(" = ", 0, 3).unwrap();
    let value = AssignmentSeparator::new(" = ", range).unwrap();
    assert!(value.isCanonical(" = "));
    assert!(!value.isCanonical("\t= "));
    assert!(!value.isCanonical("="));
}

#[test]
fn syntaxFailuresKeepTheByteIndexSeparateFromTheExplanation() {
    for index in [0, 1, 10, 100, usize::MAX] {
        let failure = Entities::SyntaxFailure::at("Problem at byte 77", index);
        assert_eq!(failure.offset, index);
        assert_eq!(
            failure.reason,
            format!("Problem at byte 77 at byte {index}")
        );
    }
}

#[test]
fn potentialRegexStartsUseTheByteAfterEveryOperatorSlash() {
    use Entities::{Token, TokenKind::*};
    for (spelling, suffix, expected) in [
        ("/", "", false),
        ("/", " ", false),
        ("/", "\n", false),
        ("/", "\r", false),
        ("/", "\t", false),
        ("/", "\u{b}", true),
        ("/", "😀", true),
        ("÷/", "^", true),
        ("÷/", " ", false),
        ("+/+/", " ", true),
        ("+", "/", false),
        ("÷", "x", false),
        ("./", "[", true),
    ] {
        for count in [0, 1, 17, 128] {
            let prefix = "💡".repeat(count);
            let source = format!("{prefix}{spelling}{suffix}");
            let span = Span::new(&source, prefix.len(), prefix.len() + spelling.len()).unwrap();
            let operator = Token { kind: symbol, span };
            assert_eq!(operator.mayStartRegex(&source), expected, "{source:?}");
            assert!(!operator.mayStartRegex(""));
            for kind in [
                word,
                whitespace,
                comment,
                literal,
                patternDelimiter,
                stringDelimiter,
                stringSegment,
                stringLayout,
                unknown,
            ] {
                assert!(!Token { kind, span }.mayStartRegex(&source));
            }
        }
    }
}

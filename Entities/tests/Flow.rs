//! Transfer original coordinates between source values.
use Entities::{Edit, Finding, Span, Token};

#[test]
fn tokenCoordinatesReconstructExactSourceBytes() {
    use Entities::TokenKind::*;
    let source = "\u{feff}let x=\"é\"\r\n// 🦀";
    let pieces = [
        (unknown, 0, 3, "\u{feff}"),
        (word, 3, 6, "let"),
        (whitespace, 6, 7, " "),
        (word, 7, 8, "x"),
        (symbol, 8, 9, "="),
        (literal, 9, 13, "\"é\""),
        (whitespace, 13, 15, "\r\n"),
        (comment, 15, 22, "// 🦀"),
    ];
    let mut restored = String::new();
    for (kind, start, end, expected) in pieces {
        let token = Token {
            kind,
            span: Span::new(source, start, end).unwrap(),
        };
        let spelling = token.span.text(source).unwrap();
        assert_eq!(spelling, expected);
        restored.push_str(spelling);
    }
    assert_eq!(
        restored.as_bytes(),
        b"\xef\xbb\xbflet x=\"\xc3\xa9\"\r\n// \xf0\x9f\xa6\x80"
    );
}

#[test]
fn findingsAndEditsRetainOriginalOffsetsAcrossReplacements() {
    let source = "é=0";
    let finding = Finding {
        ruleID: "assignmentSpacing".into(),
        span: Span::new(source, 2, 3).unwrap(),
        message: "Separate the assignment operator.".into(),
    };
    let edit = Edit {
        ruleID: finding.ruleID.clone(),
        span: finding.span,
        replacement: " = ".into(),
    };
    let mut result = source.to_owned();
    result.replace_range(edit.span.start()..edit.span.end(), &edit.replacement);
    assert_eq!(result, "é = 0");
    assert_eq!(edit.ruleID, "assignmentSpacing");
    assert_eq!(finding.span.text(source), Some("="));
}

#[test]
fn statementRolesPreserveTheExactSourceRanges() {
    use Entities::{AssignmentSeparator, Statement};
    let source = "import Kit\nlet é=1";
    let name = Span::new(source, 7, 10).unwrap();
    let separator = AssignmentSeparator::new(source, Span::new(source, 17, 18).unwrap()).unwrap();
    let fragments = [
        Statement::plainImport { module: name },
        Statement::boundary,
        Statement::binding { separator },
    ]
    .map(|statement| match statement {
        Statement::plainImport { module } => ("import", module.text(source)),
        Statement::boundary => ("boundary", None),
        Statement::binding { separator } => ("assignment", separator.span().text(source)),
    });
    assert_eq!(
        fragments,
        [
            ("import", Some("Kit")),
            ("boundary", None),
            ("assignment", Some("="))
        ]
    );
}

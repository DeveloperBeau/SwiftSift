//! The real scanner, boundary rules and edit planner share one source revision.
use EditSafety::{EditPlanner, Inspecting};
use Entities::{
    BoundaryRule::{self, *},
    Inspection, Revision,
};
use Lexer::Lexer;
use Rules::Rules;
use std::cell::RefCell;

struct Inspector {
    rule: BoundaryRule,
    inputs: RefCell<Vec<String>>,
}

impl Inspecting for Inspector {
    fn inspect(&self, source: &str) -> Result<Inspection, String> {
        self.inputs.borrow_mut().push(source.into());
        let tokens = Lexer.tokens(source)?;
        let analysis = Rules.boundaryAnalysis(source, &tokens, self.rule)?;
        Ok(Inspection {
            tokens,
            statements: vec![],
            analysis,
        })
    }
}

fn verify(rule: BoundaryRule, source: &str, expected: &str) {
    let inspector = Inspector {
        rule,
        inputs: RefCell::new(vec![]),
    };
    let planner = EditPlanner::new(&inspector);
    assert_eq!(
        planner.boundaryRevision(source, rule),
        Ok(Revision {
            source: expected.into(),
            findings: vec![]
        })
    );
    assert_eq!(inspector.inputs.take(), [source, expected]);
    assert_eq!(
        planner.boundaryRevision(expected, rule),
        Ok(Revision {
            source: expected.into(),
            findings: vec![]
        })
    );
    assert_eq!(inspector.inputs.take(), [expected]);
}

#[test]
fn boundaryCorrectionsLeaveSwiftDeclarationsAndUnrelatedStyleAlone() {
    for (rule, source, expected) in [
        (leadingWhitespace, "\n//\n", "//\n"),
        (
            leadingWhitespace,
            "\u{feff}\r\n\r\n\tlet ok = 1\r\n",
            "\u{feff}let ok = 1\r\n",
        ),
        (leadingWhitespace, "\r \t", ""),
        (trailingNewline, "let a = 0\n\n\n", "let a = 0\n"),
        (trailingNewline, "let ok = 1\r\n\r\n", "let ok = 1\r\n"),
        (
            trailingNewline,
            "let π=\"swiftlint:disable\"",
            "let π=\"swiftlint:disable\"\n",
        ),
        (linebreakAtEndOfFile, "let x = 1", "let x = 1\n"),
        (
            linebreakAtEndOfFile,
            "enum Value {\r\n case ready\r\n}",
            "enum Value {\r\n case ready\r\n}\r\n",
        ),
        (linebreaks, "let x = 1\r\n", "let x = 1\n"),
        (
            linebreaks,
            "/* π\r\n\r*/\rlet t=\"\"\"\r\n💡\r\n\"\"\"\r\n",
            "/* π\n\n*/\nlet t=\"\"\"\n💡\n\"\"\"\n",
        ),
        (
            linebreaks,
            "let s = \"swiftformat:disable\"\r\n",
            "let s = \"swiftformat:disable\"\n",
        ),
    ] {
        verify(rule, source, expected);
    }
}

#[test]
fn generatedLineRunsKeepEveryOriginalValueAndComment() {
    for count in 1..=48 {
        let source = "\u{feff}".to_string() + &"let π = \"💡\"\r\n// note\r".repeat(count);
        let expected = "\u{feff}".to_string() + &"let π = \"💡\"\n// note\n".repeat(count);
        verify(linebreaks, &source, &expected);
        verify(trailingNewline, &format!("{expected}\r\n"), &expected);
    }
}

#[test]
fn rejectedScansAndDirectivesCannotProduceACandidate() {
    for (rule, source, reason) in [
        (
            leadingWhitespace,
            "\n/*",
            "Unterminated block comment at byte 1",
        ),
        (
            trailingNewline,
            "// swiftlint:disable all\nfoo()",
            "Unsupported rule directive in a comment",
        ),
        (
            linebreaks,
            "/* swiftformat:disable */\r\n",
            "Unsupported rule directive in a comment",
        ),
        (
            linebreakAtEndOfFile,
            "let t=\"",
            "Unterminated string at byte 6",
        ),
    ] {
        let inspector = Inspector {
            rule,
            inputs: RefCell::new(vec![]),
        };
        assert_eq!(
            EditPlanner::new(&inspector).boundaryRevision(source, rule),
            Err(reason.into())
        );
        assert_eq!(inspector.inputs.take(), [source]);
    }
}

#[test]
fn aQuoteInsideABareRegexCannotConcealARealDirective() {
    for (rule, source) in [
        (
            linebreaks,
            "let r = /\"\"\"/\r\n// swiftformat:disable all\r\nlet s = /\"\"\"/\r\n",
        ),
        (
            trailingNewline,
            "let r = /\"/ // swiftlint:disable trailing_newline - matches \"",
        ),
        (
            trailingNewline,
            "let r = /\"\"\"/\n// swiftlint:disable all\nlet s = /\"\"\"/",
        ),
        (
            trailingNewline,
            "let n = 3/4\nlet t = \"swiftlint:disable\"",
        ),
        (
            linebreaks,
            "let t = \"swiftformat:disable\"\r\nlet x = /ok/\r\n// swiftformat:disable all\r\n",
        ),
        (
            trailingNewline,
            "let r = /^ \"/ // swiftlint:disable trailing_newline - matches \"",
        ),
        (
            trailingNewline,
            "let r = !/\"/ // swiftlint:disable trailing_newline - matches \"",
        ),
        (
            trailingNewline,
            "let r = x /+/ y\nlet t = \"swiftlint:disable\"",
        ),
    ] {
        let inspector = Inspector {
            rule,
            inputs: RefCell::new(vec![]),
        };
        assert_eq!(
            EditPlanner::new(&inspector).boundaryRevision(source, rule),
            Err("Ambiguous rule directive after a slash".into())
        );
        assert_eq!(inspector.inputs.take(), [source]);
        verify(
            trailingNewline,
            "let n = 3 / 4\nlet t = \"swiftlint:disable\"",
            "let n = 3 / 4\nlet t = \"swiftlint:disable\"\n",
        );
        verify(
            linebreaks,
            "let t = \"swiftformat:disable\"\r\nlet x = /ok/\r\n",
            "let t = \"swiftformat:disable\"\nlet x = /ok/\n",
        );
        verify(
            trailingNewline,
            "let n = 3 +/ 4\nlet t = \"swiftlint:disable\"",
            "let n = 3 +/ 4\nlet t = \"swiftlint:disable\"\n",
        );
        verify(linebreaks, "let x = /ok/\r\n", "let x = /ok/\n");
    }
}

#[test]
fn generatedOperatorWidthsLocateTheByteFollowingEachSlash() {
    for prefix in ["+", "!", "÷", "←"] {
        for count in 1..=16 {
            let operator = prefix.repeat(count);
            let lead = format!("let r = x {operator}/");
            let guard = Inspector {
                rule: trailingNewline,
                inputs: RefCell::new(vec![]),
            };
            let suspicious = format!("{lead}^ y\nlet t = \"swiftlint:disable\"");
            assert_eq!(
                EditPlanner::new(&guard).boundaryRevision(&suspicious, trailingNewline),
                Err("Ambiguous rule directive after a slash".into())
            );
            assert_eq!(guard.inputs.take(), [suspicious.as_str()]);
            let normal = format!("{lead} y\nlet t = \"swiftlint:disable\"");
            verify(trailingNewline, &normal, &format!("{normal}\n"));
            let other = format!("{lead}^ y\nlet t = \"swiftformat:disable\"");
            verify(trailingNewline, &other, &format!("{other}\n"));
        }
    }
}

//! Tests for transfer of exact source data and errors across all three contracts.
use Domain::{CheckedSource, Checking, SourceReading, SourceWriting};
use Entities::{Analysis, Edit, Finding, Span};
use std::cell::RefCell;

struct File {
    events: RefCell<Vec<String>>,
    failure: Option<&'static str>,
}

impl SourceReading for File {
    fn read(&self, path: &str) -> Result<String, String> {
        self.events.borrow_mut().push(format!("read {path}"));
        Ok("\u{feff}let café=1\r\n".into())
    }
}

impl Checking for File {
    fn check(&self, source: &str) -> Result<Analysis, String> {
        self.events.borrow_mut().push(format!("check {source}"));
        let span = Span::new(source, 12, 13).unwrap();
        Ok(Analysis {
            findings: vec![Finding {
                ruleID: "assignmentSpacing".into(),
                span,
                message: "Add spaces.".into(),
            }],
            edits: vec![Edit {
                ruleID: "assignmentSpacing".into(),
                span,
                replacement: " = ".into(),
            }],
        })
    }
}

impl SourceWriting for File {
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        self.events
            .borrow_mut()
            .push(format!("replace {path} {original} -> {replacement}"));
        match self.failure {
            Some(reason) => Err(reason.into()),
            None => Ok(()),
        }
    }
}

#[test]
fn originalBytesAndProposalsReachTheirReceiversExactlyOnce() {
    for (failure, expected) in [
        (None, Ok(true)),
        (Some("stale source"), Err("stale source".into())),
        (Some("read only"), Err("read only".into())),
        (None, Ok(true)),
    ] {
        let file = File {
            events: RefCell::new(Vec::new()),
            failure,
        };
        let checked = CheckedSource::read("Tests/Ü.swift", &file, &file).unwrap();
        assert_eq!(checked.source(), "\u{feff}let café=1\r\n");
        let issue = &checked.analysis().findings[0];
        assert_eq!(issue.span.text(checked.source()), Some("="));
        assert_eq!(issue.ruleID, "assignmentSpacing");
        assert_eq!(issue.message, "Add spaces.");
        let edit = &checked.analysis().edits[0];
        assert_eq!((edit.span.start(), edit.span.end()), (12, 13));
        assert_eq!(edit.ruleID, "assignmentSpacing");
        assert_eq!(edit.replacement, " = ");
        assert_eq!(
            checked.writeChanges(&file, "\u{feff}let café = 1\r\n"),
            expected
        );
        assert_eq!(
            *file.events.borrow(),
            [
                "read Tests/Ü.swift",
                "check \u{feff}let café=1\r\n",
                "replace Tests/Ü.swift \u{feff}let café=1\r\n -> \u{feff}let café = 1\r\n",
            ]
        );
    }
}

#[test]
fn lineEndingOnlyChangesStillRequireOneWrite() {
    let file = File {
        events: RefCell::new(Vec::new()),
        failure: None,
    };
    let checked = CheckedSource::read("A.swift", &file, &file).unwrap();
    assert_eq!(
        checked.writeChanges(&file, "\u{feff}let café=1\n"),
        Ok(true)
    );
    assert_eq!(
        file.events.borrow().last().unwrap(),
        "replace A.swift \u{feff}let café=1\r\n -> \u{feff}let café=1\n"
    );
}

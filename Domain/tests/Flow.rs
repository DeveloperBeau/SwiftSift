//! Tests for transfer of exact source data and errors across all four contracts.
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

impl Domain::Revising for File {
    fn revision(&self, source: &str) -> Result<Entities::Revision, String> {
        self.events.borrow_mut().push(format!("revise {source}"));
        let output = "\u{feff}let café = 1\r\nimport A\nimport A\n";
        Ok(Entities::Revision {
            source: output.into(),
            findings: vec![Finding {
                span: Span::new(output, 34, 35).unwrap(),
                ruleID: "duplicateImports".into(),
                message: "Second A".into(),
            }],
        })
    }
}

#[test]
fn aLongerRevisionCanReturnNewCoordinatesOnlyAfterPublication() {
    for failure in [None, Some("Busy"), None] {
        let file = File {
            events: RefCell::new(vec![]),
            failure,
        };
        let original = Domain::RevisedSource::read("É.swift", &file, &file).unwrap();
        let result = original.writeChanges(&file);
        if failure.is_some() {
            assert_eq!(result.unwrap_err(), "Busy");
        } else {
            let revised = result.unwrap();
            assert_eq!(
                revised.source,
                "\u{feff}let café = 1\r\nimport A\nimport A\n"
            );
            assert_eq!(revised.findings.len(), 1);
            let warning = &revised.findings[0];
            assert_eq!(warning.ruleID, "duplicateImports");
            assert_eq!((warning.span.start(), warning.span.end()), (34, 35));
            assert_eq!(warning.span.text(&revised.source), Some("A"));
            assert_eq!(warning.message, "Second A");
        }
        assert_eq!(
            *file.events.borrow(),
            [
                "read É.swift",
                "revise \u{feff}let café=1\r\n",
                "replace É.swift \u{feff}let café=1\r\n -> \u{feff}let café = 1\r\nimport A\nimport A\n"
            ]
        );
    }
}

#[test]
fn unsupportedFileSeparationNeverFallsBackToAnOrdinaryReadOrWrite() {
    let file = File {
        events: RefCell::new(Vec::new()),
        failure: None,
    };
    let reader: &dyn SourceReading = &file;
    let writer: &dyn SourceWriting = &file;
    for other in ["A", "./A", "a", "B", "δ/../A"] {
        assert_eq!(
            reader.readDistinct("A", other),
            Err("Cannot verify separate file identities".into())
        );
        assert_eq!(
            writer.replaceDistinct("A", "old", "new", other),
            Err("Cannot verify separate file identities".into())
        );
        assert!(file.events.borrow().is_empty());
        assert_eq!(reader.read("B"), Ok("\u{feff}let café=1\r\n".into()));
        assert_eq!(writer.replace("B", "old", "new"), Ok(()));
        assert_eq!(*file.events.borrow(), ["read B", "replace B old -> new"]);
        file.events.borrow_mut().clear();
    }
}

#[test]
fn preparedRevisionsKeepThePathAndBothByteSequencesUntilPublication() {
    struct Output<'a>(&'a str);
    impl Domain::Revising for Output<'_> {
        fn revision(&self, _: &str) -> Result<Entities::Revision, String> {
            Ok(Entities::Revision {
                source: self.0.into(),
                findings: vec![],
            })
        }
    }
    let file = File {
        events: RefCell::new(Vec::new()),
        failure: None,
    };
    for count in [0, 1, 2, 32, 128, 0] {
        let path = format!("Folder {count}/Résumé.swift");
        for (contents, changed) in [
            ("\u{feff}let café=1\r\n", false),
            ("\u{feff}let café=2\r\n", true),
            ("", true),
            ("\u{feff}let café=1\r\n", false),
        ] {
            let source = Domain::RevisedSource::read(&path, &file, &Output(contents)).unwrap();
            assert_eq!(source.path(), path);
            assert_eq!(source.original(), "\u{feff}let café=1\r\n");
            assert_eq!(source.revision().source, contents);
            assert!(source.revision().findings.is_empty());
            assert_eq!(source.hasChanges(), changed);
            assert!(file.startGroup(count, None).is_none());
            assert!(file.startGroup(count, Some("Profile")).is_none());
            assert_eq!(*file.events.borrow(), [format!("read {path}")]);
            file.events.borrow_mut().clear();
        }
    }
}

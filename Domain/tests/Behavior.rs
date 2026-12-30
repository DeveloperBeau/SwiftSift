//! Tests for failure boundaries and byte validation.
use Domain::{CheckedSource, Checking, SourceReading, SourceWriting};
use Entities::{Analysis, Edit, Finding, Span};
use std::cell::Cell;

struct Reader<'a>(Result<&'a str, &'a str>);

impl SourceReading for Reader<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        assert_eq!(path, "Main.swift");
        self.0.map(str::to_owned).map_err(str::to_owned)
    }
}

struct Checker {
    calls: Cell<usize>,
    result: Result<Analysis, String>,
}

impl Checking for Checker {
    fn check(&self, source: &str) -> Result<Analysis, String> {
        self.calls.set(self.calls.get() + 1);
        assert_eq!(source, "é");
        self.result.clone()
    }
}

struct UnexpectedWrite;

impl SourceWriting for UnexpectedWrite {
    fn replace(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        panic!("unchanged source attempted a write")
    }
}

#[test]
fn readFailureStopsAnalysisAndCheckerFailureStopsTheOperation() {
    let checker = Checker {
        calls: Cell::new(0),
        result: Err("incomplete".into()),
    };
    for (input, expected, calls) in [
        (Err("unavailable"), "unavailable", 0),
        (Ok("é"), "incomplete", 1),
        (Err("invalid encoding"), "invalid encoding", 1),
    ] {
        assert_eq!(
            CheckedSource::read("Main.swift", &Reader(input), &checker),
            Err(expected.into())
        );
        assert_eq!(checker.calls.get(), calls);
    }
}

#[test]
fn everyFindingAndEditMustFitTheReadBuffer() {
    let spans = [
        Span::new("é", 0, 2).unwrap(),
        Span::new("a", 0, 1).unwrap(),
        Span::new("abc", 2, 3).unwrap(),
    ];
    for (finding, edit, valid) in [
        (0, 0, true),
        (1, 0, false),
        (0, 2, false),
        (0, 0, true),
        (0, 1, false),
        (2, 0, false),
    ] {
        let issue = |index: usize| Finding {
            ruleID: "spacing".into(),
            span: spans[index],
            message: "space".into(),
        };
        let change = |index: usize| Edit {
            ruleID: "spacing".into(),
            span: spans[index],
            replacement: " ".into(),
        };
        let checker = Checker {
            calls: Cell::new(0),
            result: Ok(Analysis {
                findings: vec![issue(0), issue(finding)],
                edits: vec![change(0), change(edit)],
            }),
        };
        let result = CheckedSource::read("Main.swift", &Reader(Ok("é")), &checker);
        if valid {
            let checked = result.unwrap();
            assert_eq!(checked.analysis().findings.len(), 2);
            assert_eq!(checked.analysis().edits.len(), 2);
            assert_eq!(checked.writeChanges(&UnexpectedWrite, "é"), Ok(false));
        } else {
            assert_eq!(
                result,
                Err("Invalid source range".into()),
                "finding {finding}, edit {edit}"
            );
        }
        assert_eq!(checker.calls.get(), 1);
    }
}

struct Boundary(usize);

impl Checking for Boundary {
    fn check(&self, _: &str) -> Result<Analysis, String> {
        let span = Span::new("0123456789abcdef", self.0, self.0).unwrap();
        Ok(Analysis {
            edits: vec![Edit {
                ruleID: "insert".into(),
                span,
                replacement: " ".into(),
            }],
            findings: Vec::new(),
        })
    }
}

#[test]
fn generatedInsertionPointsAcceptOnlyKnownBoundaries() {
    for (text, width) in [("", 0), ("a", 1), ("é", 2), ("水", 3), ("🦀", 4)] {
        for count in 0..=3 {
            let source = text.repeat(count);
            for offset in 0..=16 {
                let result =
                    CheckedSource::read("Main.swift", &Reader(Ok(&source)), &Boundary(offset));
                let valid = (0..=count).any(|i| i * width == offset);
                assert_eq!(result.is_ok(), valid, "{text:?} {count} {offset}");
                if let Ok(checked) = result {
                    assert_eq!(checked.writeChanges(&UnexpectedWrite, &source), Ok(false));
                }
            }
        }
    }
}

struct Reviser<'a> {
    expected: &'a str,
    result: Result<Entities::Revision, String>,
    calls: Cell<usize>,
}

impl Domain::Revising for Reviser<'_> {
    fn revision(&self, source: &str) -> Result<Entities::Revision, String> {
        assert_eq!(source, self.expected);
        self.calls.set(self.calls.get() + 1);
        self.result.clone()
    }
}

#[test]
fn verificationErrorsCannotYieldAWriteOrASecondAttempt() {
    let reviser = Reviser {
        expected: "abc",
        result: Err("Unstable revision".into()),
        calls: Cell::new(0),
    };
    let read = |result| Domain::RevisedSource::read("Main.swift", &Reader(result), &reviser);
    assert_eq!(read(Err("Failed to read")).unwrap_err(), "Failed to read");
    assert_eq!(reviser.calls.get(), 0);
    assert_eq!(read(Ok("abc")).unwrap_err(), "Unstable revision");
    assert_eq!(reviser.calls.get(), 1);
}

#[test]
fn revisedReportsCheckEveryRangeAgainstTheOutput() {
    for start in 0..=5 {
        for end in start..=5 {
            let finding = |a, b| Finding {
                span: Span::new("12345", a, b).unwrap(),
                ruleID: "example".into(),
                message: "Remaining".into(),
            };
            let result = Entities::Revision {
                source: "é".into(),
                findings: vec![finding(0, 2), finding(start, end)],
            };
            let reviser = Reviser {
                expected: "abcde",
                result: Ok(result),
                calls: Cell::new(0),
            };
            let captured =
                Domain::RevisedSource::read("Main.swift", &Reader(Ok("abcde")), &reviser);
            if matches!((start, end), (0, 0) | (0, 2) | (2, 2)) {
                assert!(captured.is_ok());
            } else {
                assert_eq!(captured.unwrap_err(), "Invalid source range");
            }
            assert_eq!(reviser.calls.get(), 1);
        }
    }
}

#[test]
fn stableSourceReturnsTheExistingWarningWithoutAWrite() {
    let revision = Entities::Revision {
        source: "é".into(),
        findings: vec![Finding {
            span: Span::new("é", 0, 2).unwrap(),
            ruleID: "same".into(),
            message: "Keep this".into(),
        }],
    };
    let reviser = Reviser {
        expected: "é",
        result: Ok(revision),
        calls: Cell::new(0),
    };
    let source = Domain::RevisedSource::read("Main.swift", &Reader(Ok("é")), &reviser).unwrap();
    let result = source.writeChanges(&UnexpectedWrite).unwrap();
    assert_eq!(result.source, "é");
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].message, "Keep this");
    assert_eq!(reviser.calls.get(), 1);
}

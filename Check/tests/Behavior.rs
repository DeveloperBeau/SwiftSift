//! A failure at either collaborator stops the check.
use Check::CheckJob;
use Domain::{Checking, SourceReading};
use Entities::{Analysis, Edit, Finding, Span};
use std::cell::Cell;

struct Input<'a> {
    text: Result<&'a str, &'a str>,
    reads: Cell<usize>,
}
impl SourceReading for Input<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        assert_eq!(path, "A.swift");
        self.reads.set(self.reads.get() + 1);
        self.text.map(str::to_owned).map_err(str::to_owned)
    }
}
struct Response {
    analysis: Result<Analysis, String>,
    calls: Cell<usize>,
}
impl Checking for Response {
    fn check(&self, source: &str) -> Result<Analysis, String> {
        assert_eq!(source, "é");
        self.calls.set(self.calls.get() + 1);
        self.analysis.clone()
    }
}

#[test]
fn failedReadsStopBeforeTheCheckerAndAnalysisFailuresPropagateOnce() {
    let mut input = Input {
        text: Err("Missing"),
        reads: Cell::new(0),
    };
    let response = Response {
        analysis: Err("Unsupported".into()),
        calls: Cell::new(0),
    };
    for (step, text, reason, calls) in [
        (1, Err("Missing"), "Missing", 0),
        (2, Ok("é"), "Unsupported", 1),
        (3, Err("Unreadable"), "Unreadable", 1),
    ] {
        input.text = text;
        assert_eq!(
            CheckJob::new(&input, &response).run("A.swift").unwrap_err(),
            reason
        );
        assert_eq!(input.reads.get(), step);
        assert_eq!(response.calls.get(), calls);
    }
}

#[test]
fn onlyCompleteScalarRangesSurviveForFindingsAndProposals() {
    for start in 0..=5 {
        for end in start..=5 {
            for isEdit in [false, true] {
                let span = Span::new("12345", start, end).unwrap();
                let input = Input {
                    text: Ok("é"),
                    reads: Cell::new(0),
                };
                let mut analysis = Analysis {
                    findings: vec![],
                    edits: vec![],
                };
                if isEdit {
                    analysis.edits.push(Edit {
                        ruleID: "spacing".into(),
                        span,
                        replacement: " ".into(),
                    });
                } else {
                    analysis.findings.push(Finding {
                        ruleID: "spacing".into(),
                        message: "Missing space".into(),
                        span,
                    });
                }
                let response = Response {
                    analysis: Ok(analysis),
                    calls: Cell::new(0),
                };
                let result = CheckJob::new(&input, &response).run("A.swift");
                if matches!((start, end), (0, 0) | (0, 2) | (2, 2)) {
                    let checked = result.unwrap();
                    assert_eq!(checked.source(), "é");
                    assert_eq!(checked.analysis().edits.len(), usize::from(isEdit));
                    assert_eq!(checked.analysis().findings.len(), usize::from(!isEdit));
                } else {
                    assert_eq!(result.unwrap_err(), "Invalid source range");
                }
                assert_eq!((input.reads.get(), response.calls.get()), (1, 1));
            }
        }
    }
}

#[test]
fn checkingTheSamePathAgainObservesNewBytesAfterAReadError() {
    struct Changing(Cell<usize>);
    impl SourceReading for Changing {
        fn read(&self, path: &str) -> Result<String, String> {
            assert_eq!(path, "Same.swift");
            self.0.set(self.0.get() + 1);
            match self.0.get() {
                1 => Ok("".into()),
                2 => Err("Missing".into()),
                3 => Ok("let a = 2\r".into()),
                _ => panic!("unexpected retry"),
            }
        }
    }
    struct Clean(Cell<usize>);
    impl Checking for Clean {
        fn check(&self, source: &str) -> Result<Analysis, String> {
            assert_eq!(source, ["", "let a = 2\r"][self.0.get()]);
            self.0.set(self.0.get() + 1);
            Ok(Analysis {
                findings: vec![],
                edits: vec![],
            })
        }
    }
    let input = Changing(Cell::new(0));
    let response = Clean(Cell::new(0));
    let job = CheckJob::new(&input, &response);
    let first = job.run("Same.swift").unwrap();
    assert_eq!(job.run("Same.swift").unwrap_err(), "Missing");
    let last = job.run("Same.swift").unwrap();
    assert_eq!(last.source(), "let a = 2\r");
    assert_eq!(first.source(), "");
    assert_eq!((input.0.get(), response.0.get()), (3, 2));
}

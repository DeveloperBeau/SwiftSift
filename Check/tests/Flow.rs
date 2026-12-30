//! The exact file and report cross the job boundary without normalization.
use Check::CheckJob;
use Domain::{Checking, SourceReading};
use Entities::{Analysis, Edit, Finding, Span};
use std::cell::RefCell;

struct Files(RefCell<Vec<String>>);
impl SourceReading for Files {
    fn read(&self, path: &str) -> Result<String, String> {
        self.0.borrow_mut().push(format!("read {path}"));
        match path {
            "A File/é.swift" => Ok("\u{feff}let π=1\r\n".into()),
            " Clean.swift " => Ok("let k = true".into()),
            "Broken.swift" => Ok("let k=".into()),
            _ => panic!("changed input path"),
        }
    }
}
impl Checking for Files {
    fn check(&self, source: &str) -> Result<Analysis, String> {
        self.0.borrow_mut().push(format!("inspect {source}"));
        match source {
            "let k = true" => Ok(Analysis {
                findings: vec![],
                edits: vec![],
            }),
            "let k=" => Err("Incomplete".into()),
            "\u{feff}let π=1\r\n" => {
                let span = Span::new(source, 9, 10).unwrap();
                Ok(Analysis {
                    findings: vec![Finding {
                        ruleID: "assignmentSpacing".into(),
                        message: "Space".into(),
                        span,
                    }],
                    edits: vec![Edit {
                        ruleID: "assignmentSpacing".into(),
                        replacement: " = ".into(),
                        span,
                    }],
                })
            }
            _ => panic!("changed source bytes"),
        }
    }
}

#[test]
fn interleavedFilesKeepTheirOwnBytesAndReportsInOneCheckPerFile() {
    let files = Files(RefCell::new(Vec::new()));
    let job = CheckJob::new(&files, &files);
    let first = job.run("A File/é.swift").unwrap();
    assert_eq!(job.run("Broken.swift").unwrap_err(), "Incomplete");
    let clean = job.run(" Clean.swift ").unwrap();
    assert_eq!(clean.source(), "let k = true");
    assert_eq!(
        clean.analysis(),
        &Analysis {
            findings: vec![],
            edits: vec![]
        }
    );
    assert_eq!(first.source().as_bytes(), b"\xef\xbb\xbflet \xcf\x80=1\r\n");
    let report = first.analysis();
    assert_eq!((report.findings.len(), report.edits.len()), (1, 1));
    let finding = &report.findings[0];
    let proposal = &report.edits[0];
    assert_eq!((finding.span.start(), finding.span.end()), (9, 10));
    assert_eq!(finding.ruleID, "assignmentSpacing");
    assert_eq!(finding.message, "Space");
    assert_eq!((proposal.span.start(), proposal.span.end()), (9, 10));
    assert_eq!(proposal.replacement, " = ");
    assert_eq!(proposal.ruleID, "assignmentSpacing");
    assert_eq!(
        *files.0.borrow(),
        [
            "read A File/é.swift",
            "inspect \u{feff}let π=1\r\n",
            "read Broken.swift",
            "inspect let k=",
            "read  Clean.swift ",
            "inspect let k = true"
        ]
    );
}

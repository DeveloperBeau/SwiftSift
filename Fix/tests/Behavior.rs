//! The first failure stops the job without publication or a retry.
use Domain::{Revising, SourceReading, SourceWriting};
use Entities::{Finding, Revision, Span};
use Fix::FixJob;
use std::cell::RefCell;

struct Case<'a> {
    failure: &'a str,
    events: RefCell<Vec<String>>,
}

impl SourceReading for Case<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        self.events.borrow_mut().push(format!("read {path}"));
        if self.failure == "read" {
            return Err("Read error".into());
        }
        Ok("abc".into())
    }
}

impl Revising for Case<'_> {
    fn revision(&self, source: &str) -> Result<Revision, String> {
        self.events.borrow_mut().push(format!("revise {source}"));
        if self.failure == "revision" {
            return Err("Unstable".into());
        }
        let end = if self.failure == "range" { 1 } else { 2 };
        let span = Span::new("abc", 0, end).unwrap();
        Ok(Revision {
            source: "é".into(),
            findings: vec![Finding {
                ruleID: "remaining".into(),
                message: "Accent".into(),
                span,
            }],
        })
    }
}

impl SourceWriting for Case<'_> {
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        self.events
            .borrow_mut()
            .push(format!("write {path} {original} {replacement}"));
        if self.failure == "write" {
            return Err("Stale".into());
        }
        Ok(())
    }
}

#[test]
fn failuresEndAtTheirOwnStageAndReturnNoStaleReport() {
    let sequence = ["read A.swift", "revise abc", "write A.swift abc é"];
    for (fault, reason, count) in [
        ("read", "Read error", 1),
        ("revision", "Unstable", 2),
        ("range", "Invalid source range", 2),
        ("write", "Stale", 3),
        ("none", "", 3),
        ("read", "Read error", 1),
    ] {
        let case = Case {
            failure: fault,
            events: RefCell::new(vec![]),
        };
        let result = FixJob::new(&case, &case, &case).run("A.swift");
        if fault == "none" {
            let revised = result.unwrap();
            assert_eq!(revised.source, "é");
            assert_eq!(revised.findings.len(), 1);
            assert_eq!(revised.findings[0].message, "Accent");
            assert_eq!(revised.findings[0].ruleID, "remaining");
            assert_eq!(
                (
                    revised.findings[0].span.start(),
                    revised.findings[0].span.end()
                ),
                (0, 2)
            );
        } else {
            assert_eq!(result.unwrap_err(), reason);
        }
        assert_eq!(*case.events.borrow(), sequence[..count]);
    }
}

#[test]
fn preparationValidatesTheRevisionWithoutCallingTheWriter() {
    for (fault, reason, events) in [
        ("none", "", 2),
        ("read", "Read error", 1),
        ("range", "Invalid source range", 2),
        ("revision", "Unstable", 2),
        ("write", "", 2),
    ] {
        let file = Case {
            failure: fault,
            events: RefCell::new(vec![]),
        };
        let result = FixJob::new(&file, &file, &file).prepare("B.swift");
        if reason.is_empty() {
            let prepared = result.unwrap();
            assert_eq!(prepared.path(), "B.swift");
            assert_eq!(prepared.original(), "abc");
            assert_eq!(prepared.revision().source, "é");
            assert_eq!(prepared.revision().findings[0].message, "Accent");
        } else {
            assert_eq!(result.unwrap_err(), reason);
        }
        assert_eq!(
            *file.events.borrow(),
            ["read B.swift", "revise abc"][..events]
        );
    }
}

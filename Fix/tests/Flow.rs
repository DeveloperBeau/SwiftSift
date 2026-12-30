//! A verified replacement reaches its original file exactly once.
use Domain::{Revising, SourceReading, SourceWriting};
use Entities::{Finding, Revision, Span};
use Fix::FixJob;
use std::cell::{Cell, RefCell};

struct Document<'a> {
    path: &'a str,
    before: &'a str,
    after: &'a str,
    contents: RefCell<String>,
    reads: Cell<usize>,
    inspections: Cell<usize>,
    writes: Cell<usize>,
}

impl SourceReading for Document<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        assert_eq!(path, self.path);
        self.reads.set(self.reads.get() + 1);
        Ok(self.contents.borrow().clone())
    }
}

impl Revising for Document<'_> {
    fn revision(&self, source: &str) -> Result<Revision, String> {
        let index = self.inspections.get();
        assert_eq!(self.reads.get(), index + 1);
        assert_eq!(source, if index == 0 { self.before } else { self.after });
        self.inspections.set(index + 1);
        let start = self.after.len() - 1;
        Ok(Revision {
            source: self.after.into(),
            findings: vec![Finding {
                ruleID: "duplicateImports".into(),
                span: Span::new(self.after, start, start + 1).unwrap(),
                message: "Repeated A".into(),
            }],
        })
    }
}

impl SourceWriting for Document<'_> {
    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        assert_eq!(self.inspections.get(), 1);
        assert_eq!(self.writes.get(), 0);
        assert_eq!(path, self.path);
        assert_eq!(original, self.before);
        assert_eq!(replacement, self.after);
        assert_ne!(original, replacement);
        self.writes.set(1);
        self.contents.replace(replacement.into());
        Ok(())
    }
}

#[test]
fn generatedCorrectionsReturnRevisedWarningsAndSkipSecondWrites() {
    for n in 0..=64 {
        let path = format!("Test Folder/Case {n} 🌿.swift");
        let prefix = format!("\u{feff}// {}\r\n", "🍏".repeat(n));
        let before = format!("{prefix}let x=1\r\nimport A\r\nimport A");
        let after = format!("{prefix}let x = 1\r\nimport A\r\nimport A");
        for (input, count) in [(after.as_str(), 0), (before.as_str(), 1)] {
            let document = Document {
                path: &path,
                before: input,
                after: &after,
                contents: RefCell::new(input.into()),
                reads: Cell::new(0),
                inspections: Cell::new(0),
                writes: Cell::new(0),
            };
            let job = FixJob::new(&document, &document, &document);
            for step in 1..=2 {
                let result = job.run(&path).unwrap();
                assert_eq!(result.source, after);
                assert_eq!(*document.contents.borrow(), after);
                assert_eq!(
                    (
                        document.reads.get(),
                        document.inspections.get(),
                        document.writes.get()
                    ),
                    (step, step, count)
                );
                assert_eq!(result.findings.len(), 1);
                let warning = &result.findings[0];
                assert_eq!(warning.ruleID, "duplicateImports");
                assert_eq!(warning.message, "Repeated A");
                assert_eq!(
                    (warning.span.start(), warning.span.end()),
                    (36 + n * 4, 37 + n * 4)
                );
                assert_eq!(warning.span.text(&result.source), Some("A"));
            }
        }
    }
}

#[test]
fn oneJobPreservesEachPathAndWritesEqualLengthChangesOnlyOnce() {
    struct Paths(RefCell<Vec<String>>);
    impl SourceReading for Paths {
        fn read(&self, path: &str) -> Result<String, String> {
            self.0.borrow_mut().push(format!("read {path}"));
            match path {
                " A.swift " => Ok("a\r".into()),
                "B.swift" => Ok("".into()),
                "C.swift" => Ok("c\n".into()),
                _ => panic!("unexpected path"),
            }
        }
    }

    impl Revising for Paths {
        fn revision(&self, source: &str) -> Result<Revision, String> {
            self.0.borrow_mut().push(format!("inspect {source}"));
            let output = match source {
                "a\r" => "a\n",
                "" => "",
                "c\n" => "c\r",
                _ => panic!("unexpected bytes"),
            };
            Ok(Revision {
                source: output.into(),
                findings: vec![],
            })
        }
    }

    impl SourceWriting for Paths {
        fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
            self.0
                .borrow_mut()
                .push(format!("write {path} {original} {replacement}"));
            if path == " A.swift " {
                return Err("Changed on disk".into());
            }
            Ok(())
        }
    }
    let paths = Paths(RefCell::new(vec![]));
    let job = FixJob::new(&paths, &paths, &paths);
    assert_eq!(job.run(" A.swift ").unwrap_err(), "Changed on disk");
    assert_eq!(
        job.run("B.swift"),
        Ok(Revision {
            source: "".into(),
            findings: vec![]
        })
    );
    assert_eq!(
        job.run("C.swift"),
        Ok(Revision {
            source: "c\r".into(),
            findings: vec![]
        })
    );
    assert_eq!(
        *paths.0.borrow(),
        [
            "read  A.swift ",
            "inspect a\r",
            "write  A.swift  a\r a\n",
            "read B.swift",
            "inspect ",
            "read C.swift",
            "inspect c\n",
            "write C.swift c\n c\r",
        ]
    );
}

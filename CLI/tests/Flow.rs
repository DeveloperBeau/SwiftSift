//! Full command execution with in-memory files and captured output.
#[path = "Support/CallChecks.rs"]
mod CallChecks;
#[path = "Support/CompactKeywords.rs"]
mod CompactKeywords;
#[path = "Support/ConfiguredRules.rs"]
mod ConfiguredRules;
#[path = "Support/ProfileExamples.rs"]
mod ProfileExamples;
#[path = "Support/RuleReports.rs"]
mod RuleReports;
#[path = "Support/Closed.rs"]
mod Streams;

use Domain::{SourceReading, SourceWriting};
use Streams::Closed;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;

struct Files {
    data: RefCell<BTreeMap<String, String>>,
    events: RefCell<Vec<String>>,
    rejected: Option<String>,
    guards: RefCell<Vec<String>>,
    readAlias: Option<&'static str>,
    writeAlias: Option<&'static str>,
}

impl Files {
    fn new(files: &[(&str, &str)], rejected: Option<&str>) -> Self {
        Self {
            data: RefCell::new(
                files
                    .iter()
                    .map(|(p, t)| (p.to_string(), t.to_string()))
                    .collect(),
            ),
            events: RefCell::new(vec![]),
            rejected: rejected.map(str::to_owned),
            guards: RefCell::new(vec![]),
            readAlias: None,
            writeAlias: None,
        }
    }

    fn run(&self, arguments: &[&str]) -> (u8, String) {
        let mut output = Vec::new();
        let mut errors = Vec::new();
        let status = CLI::run(
            arguments.iter().map(OsString::from),
            self,
            self,
            &mut output,
            &mut errors,
        );
        assert!(output.is_empty());
        (status, String::from_utf8(errors).unwrap())
    }

    fn contents(&self, path: &str) -> String {
        self.data.borrow()[path].clone()
    }

    fn calls(&self) -> Vec<String> {
        self.events.take()
    }
}

fn selected(files: &Files, arguments: &[&str]) -> (u8, String, String) {
    let mut output = vec![];
    let mut diagnostics = vec![];
    let status = CLI::run(
        arguments.iter().map(OsString::from),
        files,
        files,
        &mut output,
        &mut diagnostics,
    );
    (
        status,
        String::from_utf8(output).unwrap(),
        String::from_utf8(diagnostics).unwrap(),
    )
}

impl SourceReading for Files {
    fn readDistinct(&self, path: &str, protected: &str) -> Result<String, String> {
        assert!(self.data.borrow().contains_key(protected));
        assert_ne!(path, protected);
        self.guards
            .borrow_mut()
            .push(format!("read {path} excluding {protected}"));
        if self.readAlias == Some(path) {
            return Err("Alias on read".into());
        }
        self.read(path)
    }

    fn read(&self, path: &str) -> Result<String, String> {
        self.events.borrow_mut().push(format!("read {path}"));
        self.data
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| "Missing".to_owned())
    }
}

impl SourceWriting for Files {
    fn replaceDistinct(
        &self,
        path: &str,
        original: &str,
        replacement: &str,
        protected: &str,
    ) -> Result<(), String> {
        assert!(self.data.borrow().contains_key(protected));
        assert_ne!(path, protected);
        self.guards
            .borrow_mut()
            .push(format!("write {path} excluding {protected}"));
        if self.writeAlias == Some(path) {
            return Err("Alias on write".into());
        }
        self.replace(path, original, replacement)
    }

    fn replace(&self, path: &str, original: &str, replacement: &str) -> Result<(), String> {
        self.events
            .borrow_mut()
            .push(format!("write {path} {original} -> {replacement}"));
        assert_eq!(self.contents(path), original);
        assert_ne!(original, replacement);
        if self.rejected.as_deref() == Some(path) {
            return Err("Changed on disk".into());
        }
        self.data
            .borrow_mut()
            .insert(path.into(), replacement.into());
        Ok(())
    }
}

#[test]
fn checkPreservesBytesAndFixReturnsRemainingWarningsWithoutASecondWrite() {
    let path = "A File/λ.swift";
    let before = "\u{feff}let π=1\r\nlet 💡\t=  2\rimport A\nimport A";
    let after = "\u{feff}let π = 1\r\nlet 💡 = 2\rimport A\nimport A";
    let files = Files::new(&[(path, before)], None);
    let duplicate = "A File/λ.swift:4:8: warning: Module 'A' was already imported in this block. [duplicateImports]\n";
    let expected = concat!(
        "A File/λ.swift:1:10: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        "A File/λ.swift:2:9: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        "A File/λ.swift:4:8: warning: Module 'A' was already imported in this block. [duplicateImports]\n"
    );
    assert_eq!(files.run(&["check", path, path]), (1, expected.into()));
    assert_eq!(files.calls(), ["read A File/λ.swift"]);
    assert_eq!(files.contents(path), before);
    assert_eq!(files.run(&["fix", path, path]), (1, duplicate.into()));
    assert_eq!(
        files.calls(),
        [
            "read A File/λ.swift",
            "write A File/λ.swift \u{feff}let π=1\r\nlet 💡\t=  2\rimport A\nimport A -> \u{feff}let π = 1\r\nlet 💡 = 2\rimport A\nimport A"
        ]
    );
    assert_eq!(files.contents(path), after);
    for command in ["fix", "check"] {
        assert_eq!(files.run(&[command, path]), (1, duplicate.into()));
        assert_eq!(files.calls(), ["read A File/λ.swift"]);
        assert_eq!(files.contents(path), after);
    }
}

#[test]
fn theFirstPathMarkerEnablesLiteralPathsInFirstOccurrenceOrder() {
    let files = Files::new(
        &[
            ("-x", "let x=1"),
            ("--", ""),
            (" spaced ", "// comment"),
            ("--help", "let y=3"),
        ],
        None,
    );
    assert_eq!(
        files.run(&["fix", "--", "-x", "--", "-x", " spaced ", "--help", "--"]),
        (0, String::new())
    );
    assert_eq!(
        files.calls(),
        [
            "read -x",
            "write -x let x=1 -> let x = 1",
            "read --",
            "read  spaced ",
            "read --help",
            "write --help let y=3 -> let y = 3"
        ]
    );
    assert_eq!(files.contents("-x"), "let x = 1");
    assert_eq!(files.contents("--help"), "let y = 3");
    assert_eq!(
        files.run(&["check", "--", "--help", "--help", "--", "-x"]),
        (0, String::new())
    );
    assert_eq!(files.calls(), ["read --help", "read --", "read -x"]);
}

#[test]
fn perFileErrorsOutrankLaterWarningsAndDoNotSuppressIndependentCorrections() {
    let files = Files::new(
        &[
            ("Busy", "let n=1\nimport B\nimport B"),
            ("Valid", "var n=2\n"),
            ("Warning", "import Swift\nimport Swift\n"),
            ("Clean", ""),
        ],
        Some("Busy"),
    );
    let expected = concat!(
        "Missing: error: Missing\n",
        "Busy: error: Changed on disk\n",
        "Warning:2:8: warning: Module 'Swift' was already imported in this block. [duplicateImports]\n"
    );
    assert_eq!(
        files.run(&[
            "fix", "Missing", "Busy", "Valid", "Warning", "Clean", "Missing"
        ]),
        (2, expected.into())
    );
    assert_eq!(
        files.calls(),
        [
            "read Missing",
            "read Busy",
            "write Busy let n=1\nimport B\nimport B -> let n = 1\nimport B\nimport B",
            "read Valid",
            "write Valid var n=2\n -> var n = 2\n",
            "read Warning",
            "read Clean"
        ]
    );
    assert_eq!(files.contents("Busy"), "let n=1\nimport B\nimport B");
    assert_eq!(files.contents("Valid"), "var n = 2\n");
    assert_eq!(files.contents("Warning"), "import Swift\nimport Swift\n");
    let laterError = concat!(
        "Warning:2:8: warning: Module 'Swift' was already imported in this block. [duplicateImports]\n",
        "Missing: error: Missing\n"
    );
    assert_eq!(
        files.run(&["check", "Warning", "Missing"]),
        (2, laterError.into())
    );
    assert_eq!(files.calls(), ["read Warning", "read Missing"]);
}

#[test]
fn malformedSuffixesCannotPublishAnEarlierProposal() {
    for (input, message) in [
        (
            "let a=1\nlet b=",
            "2:1: error: Unsupported or malformed statement at byte 8",
        ),
        ("let a=1\n#if DEBUG\nlet b=2", "2:1: error: Missing #endif"),
        (
            "let a=1\n/*",
            "2:1: error: Unterminated block comment at byte 8",
        ),
        (
            "let a=1\nlet b=\"",
            "2:7: error: Unterminated string at byte 14",
        ),
        (
            "let a=1\nlet b=3==2",
            "2:8: error: Unsupported token at byte 15",
        ),
    ] {
        let files = Files::new(&[("Bad.swift", input)], None);
        for mode in ["check", "fix"] {
            assert_eq!(
                files.run(&[mode, "Bad.swift"]),
                (2, format!("Bad.swift:{message}\n"))
            );
            assert_eq!(files.calls(), ["read Bad.swift"]);
            assert_eq!(files.contents("Bad.swift"), input);
        }
    }
}

#[test]
fn generatedControlsPreserveCommentStringsAndConditionalBodies() {
    let mut count = 0;
    for ending in ["\n", "\r", "\r\n"] {
        for (name, column) in [("x", 6), ("é", 7), ("💡", 9)] {
            for width in 0..=8 {
                let indent = "\t".repeat(width);
                let head = format!(
                    "// let x=3{ending}import A{ending}#if DEBUG{ending}import A{ending}let inner=1{ending}#else{ending}import A{ending}#endif{ending}import A{ending}"
                );
                let correct = format!("{head}{indent}let {name} = #\"let x=2\"#");
                let issue = format!("{head}{indent}let {name}=#\"let x=2\"#");
                let warning = format!(
                    "File.swift:10:{}: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
                    column + width
                );
                for (input, status, message) in [(&correct, 0, ""), (&issue, 1, warning.as_str())] {
                    let files = Files::new(&[("File.swift", input)], None);
                    assert_eq!(
                        files.run(&["check", "File.swift"]),
                        (status, message.into())
                    );
                    assert_eq!(files.calls(), ["read File.swift"]);
                    assert_eq!(files.contents("File.swift"), *input);
                    assert_eq!(files.run(&["fix", "File.swift"]), (0, String::new()));
                    assert_eq!(files.contents("File.swift"), correct);
                    let mut calls = vec![String::from("read File.swift")];
                    if status == 1 {
                        calls.push(format!("write File.swift {issue} -> {correct}"));
                    }
                    assert_eq!(files.calls(), calls);
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 162);
}

#[test]
fn failingDiagnosticOutputStopsBeforeAnyLaterWrite() {
    let files = Files::new(
        &[("Warning", "import A\nimport A"), ("Later", "let a=1")],
        None,
    );
    for mut stream in [Closed::duringWrite, Closed::duringFlush] {
        for first in ["Warning", "Gone"] {
            let mut output = vec![];
            let status = CLI::run(
                ["fix", first, "Later"].map(OsString::from),
                &files,
                &files,
                &mut output,
                &mut stream,
            );
            assert_eq!(status, 2);
            assert_eq!(files.calls(), [format!("read {first}")]);
            assert_eq!(files.contents("Later"), "let a=1");
            assert!(output.is_empty());
        }
    }
}

#[test]
fn cleanFilesDoNotClearEarlierWarningsOrTouchUnusedStreams() {
    let files = Files::new(&[("Warning", "let x=1"), ("Clean", "// café")], None);
    let mut diagnostics = vec![];
    let args = ["check", "Warning", "Clean"].map(OsString::from);
    assert_eq!(
        CLI::run(
            args,
            &files,
            &files,
            &mut Closed::duringWrite,
            &mut diagnostics
        ),
        1
    );
    assert_eq!(
        String::from_utf8(diagnostics).unwrap(),
        "Warning:1:6: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n"
    );
    assert_eq!(files.calls(), ["read Warning", "read Clean"]);
    for (mut output, mut diagnostics) in [
        (Closed::duringWrite, Closed::duringWrite),
        (Closed::duringFlush, Closed::duringFlush),
    ] {
        let args = ["fix", "Clean"].map(OsString::from);
        assert_eq!(
            CLI::run(args, &files, &files, &mut output, &mut diagnostics),
            0
        );
        assert_eq!(files.calls(), ["read Clean"]);
    }
}

#[test]
fn aReadErrorDoesNotHideASecondCleanFileOrChangeItsBytes() {
    let files = Files::new(&[("A", "let n = 1"), ("B", "let x = 2")], None);
    for mode in ["fix", "check"] {
        assert_eq!(
            files.run(&[mode, "A", "Missing", "B"]),
            (2, "Missing: error: Missing\n".into())
        );
        assert_eq!(files.calls(), ["read A", "read Missing", "read B"]);
        assert_eq!(files.contents("A"), "let n = 1");
        assert_eq!(files.contents("B"), "let x = 2");
    }
}

#[test]
fn distinctPathSpellingsAndInterleavedFindingsKeepArgumentOrder() {
    let files = Files::new(
        &[
            (
                "first.swift",
                "let a=1\nimport A\nimport B\nimport A\nlet end=2",
            ),
            ("FIRST.swift", "var word=1"),
            ("./first.swift", "import Test\nimport Test"),
        ],
        None,
    );
    let report = concat!(
        "first.swift:1:6: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        "first.swift:4:8: warning: Module 'A' was already imported in this block. [duplicateImports]\n",
        "first.swift:5:8: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        "FIRST.swift:1:9: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        "./first.swift:2:8: warning: Module 'Test' was already imported in this block. [duplicateImports]\n"
    );
    let paths = [
        "check",
        "first.swift",
        "FIRST.swift",
        "./first.swift",
        "first.swift",
    ];
    assert_eq!(files.run(&paths), (1, report.into()));
    assert_eq!(
        files.calls(),
        ["read first.swift", "read FIRST.swift", "read ./first.swift"]
    );
}

#[test]
fn partialOutputWritesPreserveCompleteDiagnosticsAndFlushBeforeTheNextFile() {
    use std::io::{self, Write};
    struct Prefixes {
        accepted: Vec<u8>,
        batches: Vec<String>,
    }
    impl Write for Prefixes {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let count = bytes.len().min(2);
            self.accepted.extend_from_slice(&bytes[..count]);
            Ok(count)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.batches
                .push(String::from_utf8(std::mem::take(&mut self.accepted)).unwrap());
            Ok(())
        }
    }
    let files = Files::new(
        &[
            ("🍏.swift", "import É\nimport É\nimport É"),
            ("A", "let z=2"),
        ],
        None,
    );
    let mut diagnostics = Prefixes {
        accepted: vec![],
        batches: vec![],
    };
    let args = ["check", "🍏.swift", "A"].map(OsString::from);
    assert_eq!(
        CLI::run(args, &files, &files, &mut vec![], &mut diagnostics),
        1
    );
    assert!(diagnostics.accepted.is_empty());
    assert_eq!(
        diagnostics.batches,
        [
            concat!(
                "🍏.swift:2:8: warning: Module 'É' was already imported in this block. [duplicateImports]\n",
                "🍏.swift:3:8: warning: Module 'É' was already imported in this block. [duplicateImports]\n"
            ),
            "A:1:6: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n",
        ]
    );
    assert_eq!(files.calls(), ["read 🍏.swift", "read A"]);
}

#[test]
fn interleavedErrorsUseOriginalByteColumnsAndNeverReuseAPreviousPosition() {
    for ending in ["\r", "\n", "\r\n"] {
        for (name, column) in [("x", 7), ("π", 8), ("💡", 10)] {
            for width in 0..=16 {
                let indent = "\t".repeat(width);
                let first = format!("// π{ending}");
                let bad = format!("{first}{indent}let {name}=\"");
                let offset = first.len() + width + column - 1;
                let expected = format!(
                    "Sample π.swift:2:{}: error: Unterminated string at byte {offset}\nMissing: error: Missing\n",
                    column + width
                );
                for mode in ["check", "fix"] {
                    let files =
                        Files::new(&[("Sample π.swift", &bad), ("Good", "let a = 1")], None);
                    assert_eq!(
                        files.run(&[mode, "Sample π.swift", "Missing", "Good"]),
                        (2, expected.clone())
                    );
                    assert_eq!(
                        files.calls(),
                        ["read Sample π.swift", "read Missing", "read Good"]
                    );
                    assert_eq!(files.contents("Sample π.swift"), bad);
                    assert_eq!(files.run(&[mode, "Good"]), (0, String::new()));
                    assert_eq!(files.calls(), ["read Good"]);
                }
            }
        }
    }
}

#[test]
fn malformedStatementsAndUnmatchedConditionsIdentifyTheirOpeningFragments() {
    for (input, message) in [
        ("  #if DEBUG\nlet x=1", "1:3: error: Missing #endif"),
        (
            "#if OUTER\r\n\t#if INNER\r\n#else\n",
            "2:2: error: Missing #endif",
        ),
        (
            "#if OUTER\n  #if INNER\n#endif\n",
            "1:1: error: Missing #endif",
        ),
        (
            "// safe\n  import",
            "2:3: error: Unsupported or malformed statement at byte 10",
        ),
        (
            "\u{feff}\t/*",
            "1:5: error: Unterminated block comment at byte 4",
        ),
        (
            "// π\r\n\tlet name = ",
            "2:2: error: Unsupported or malformed statement at byte 8",
        ),
        (
            "let a=1\nlet b=3==2",
            "2:8: error: Unsupported token at byte 15",
        ),
    ] {
        for mode in ["check", "fix"] {
            let files = Files::new(&[("S.swift", input)], None);
            assert_eq!(
                files.run(&[mode, "S.swift"]),
                (2, format!("S.swift:{message}\n"))
            );
            assert_eq!(files.calls(), ["read S.swift"]);
            assert_eq!(files.contents("S.swift"), input);
        }
    }
}

#[test]
fn aDeepDirectiveErrorPointsToTheRejectedOpeningAndPreservesTheNextWarning() {
    let deep = "#if A\n".repeat(256);
    let files = Files::new(
        &[("Deep.swift", &deep), ("Next.swift", "// π\r\n\tlet x=2")],
        None,
    );
    assert_eq!(
        files.run(&["check", "Deep.swift", "Next.swift"]),
        (2, concat!(
            "Deep.swift:256:1: error: Conditional nesting limit at byte 1530\n",
            "Next.swift:2:7: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n"
        ).into())
    );
    assert_eq!(files.calls(), ["read Deep.swift", "read Next.swift"]);
    assert_eq!(files.contents("Deep.swift"), deep);
    assert_eq!(files.contents("Next.swift"), "// π\r\n\tlet x=2");
}

#[test]
fn listingReadsOneProfileAndReportsSelectionsBeforeCheckingAnySwiftFiles() {
    let valid = concat!(
        "schema=1\n[lint]\nrules=['todo','trailingComma','emptyCount']\n",
        "analyze=['unusedImport']\n[format]\nrules=['trailingCommas','indent']\n",
        "[format.settings]\ntrailingCommas='collections-only'\n"
    );
    let invalid = "schema=1\n[lint]\nrules=['todo','typo']";
    let files = Files::new(&[("Style π", valid), ("Broken", invalid)], None);
    let exact = concat!(
        "lint/emptyCount\nlint/todo\nlint/trailingComma\nanalyze/unusedImport\n",
        "format/indent\nformat/trailingCommas\nprefer trailingCommas over trailingComma\n"
    );
    for (name, status, report, error) in [
        ("Missing", 2, "", "Missing: error: Missing\n"),
        ("Style π", 0, exact, ""),
        ("Broken", 2, "", "Broken: error: Unknown lint rule typo.\n"),
        ("Style π", 0, exact, ""),
    ] {
        let mut output = Vec::new();
        let mut diagnostics = Vec::new();
        let result = CLI::run(
            ["rules".into(), "--config".into(), name.into()],
            &files,
            &files,
            &mut output,
            &mut diagnostics,
        );
        assert_eq!(result, status);
        assert_eq!(output, report.as_bytes());
        assert_eq!(diagnostics, error.as_bytes());
        assert_eq!(files.calls(), [format!("read {name}")]);
        assert_eq!(files.contents("Style π"), valid);
        assert_eq!(files.contents("Broken"), invalid);
    }
}

#[test]
fn malformedSelectionArgumentsStopBeforeConfigurationAccess() {
    let files = Files::new(&[("Style", "schema=1"), ("-file", "schema=1")], None);
    for invalid in [
        vec!["rules", "--config", "Style", "other"],
        vec!["rules", "--config", "-file"],
        vec!["rules", "wrong", "Style"],
        vec!["rules", "--config", ""],
        vec!["rules", "--config", "bad\rpath"],
    ] {
        let mut out = Vec::new();
        let mut errors = Vec::new();
        let status = CLI::run(
            invalid.into_iter().map(OsString::from),
            &files,
            &files,
            &mut out,
            &mut errors,
        );
        assert_eq!(status, 2);
        assert!(out.is_empty());
        assert!(errors.starts_with(b"sift: error: Expected "));
        assert!(files.calls().is_empty());
    }
}

#[test]
fn configurationFailuresFlushOnceAndNeverWriteASelection() {
    use std::io::{self, Write};

    struct Buffer {
        bytes: Vec<u8>,
        sent: Vec<u8>,
        flushes: usize,
        refusesWrite: bool,
        refusesFlush: bool,
    }

    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.refusesWrite {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            if self.refusesFlush {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.sent.append(&mut self.bytes);
            Ok(())
        }
    }

    let files = Files::new(&[("Bad", "schema=1\n[lint]\nrules=['open\n")], None);
    for (name, expected) in [
        ("Bad", "Bad: error: Unterminated string at line 3.\n"),
        ("Missing", "Missing: error: Missing\n"),
    ] {
        for (refusesWrite, refusesFlush) in [(false, false), (true, false), (false, true)] {
            let mut log = Buffer {
                bytes: vec![],
                sent: vec![],
                flushes: 0,
                refusesWrite,
                refusesFlush,
            };
            let mut out = Vec::new();
            assert_eq!(
                CLI::run(
                    ["rules".into(), "--config".into(), name.into()],
                    &files,
                    &files,
                    &mut out,
                    &mut log
                ),
                2
            );
            assert!(out.is_empty());
            assert_eq!(log.flushes, usize::from(!refusesWrite));
            assert_eq!(
                log.sent,
                if refusesWrite || refusesFlush {
                    b"".as_slice()
                } else {
                    expected.as_bytes()
                }
            );
            assert_eq!(
                log.bytes,
                if refusesFlush {
                    expected.as_bytes()
                } else {
                    b"".as_slice()
                }
            );
            assert_eq!(files.calls(), [format!("read {name}")]);
        }
    }
}

#[test]
fn aCompleteTokenDoesNotAuthorizeUnsupportedDeclarationEdits() {
    for fragment in [
        "let π=$0",
        "let $amount=1",
        "var projected$value=3",
        "import π$0",
        "let tuple=values.0.1",
        "let scale=1.2e-7",
        "let x=0b101",
        "let x=0o75",
        "let x=0xFF",
        "let x=0xF.1p2",
        "let x=#file",
        "#if_ DEBUG\n#endif",
        "#if$flag\n#endif",
        "#ifπ\n#endif",
    ] {
        let source = format!("let prior=1\n{fragment}");
        let files = Files::new(&[("A", &source), ("B", "let v=31")], None);
        for mode in ["check", "fix"] {
            let (code, errors) = files.run(&[mode, "A"]);
            assert_eq!(code, 2, "{fragment}");
            assert!(errors.starts_with("A:2:"), "{errors}");
            assert_eq!(files.contents("A"), source);
            assert_eq!(files.calls(), ["read A"]);
        }
        assert_eq!(files.run(&["fix", "B"]), (0, String::new()));
        assert_eq!(files.contents("B"), "let v = 31");
    }
}

#[test]
fn selectedLineEditsPreserveCompoundExpressionsAndRejectAnUnfinishedSuffix() {
    for (source, expected) in [
        (
            "let value = values.map { $0.0.1 + 1.2e-3 }\r\n",
            "let value = values.map { $0.0.1 + 1.2e-3 }\n",
        ),
        (
            "let color = #colorLiteral(red: 0.1, green: 0.2, blue: 0.3, alpha: 1)\r",
            "let color = #colorLiteral(red: 0.1, green: 0.2, blue: 0.3, alpha: 1)\n",
        ),
        (
            "#if DEBUG\r\nlet π = 0x1.fp3\r\n#else\r\nlet π = 0b100\r\n#endif",
            "#if DEBUG\nlet π = 0x1.fp3\n#else\nlet π = 0b100\n#endif",
        ),
    ] {
        let broken = format!("{source}/*");
        let files = Files::new(&[("A", source), ("B", &broken)], None);
        assert_eq!(
            files.run(&["fix", "--rule", "format/linebreaks", "A"]),
            (0, String::new())
        );
        assert_eq!(files.contents("A"), expected);
        assert_eq!(
            files.calls(),
            ["read A", &format!("write A {source} -> {expected}")]
        );
        for path in ["B", "A", "B"] {
            let (status, errors) = files.run(&["fix", "--rule", "format/linebreaks", path]);
            assert_eq!(status, if path == "B" { 2 } else { 0 });
            if path == "B" {
                assert!(errors.ends_with(&format!(
                    "Unterminated block comment at byte {}\n",
                    source.len()
                )));
            } else {
                assert_eq!(errors, "");
            }
            assert_eq!(files.calls(), [format!("read {path}")]);
            assert_eq!(files.contents("A"), expected);
            assert_eq!(files.contents("B"), broken);
        }
    }
}

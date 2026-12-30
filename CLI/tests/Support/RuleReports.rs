use super::{Closed, Files, OsString};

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

#[test]
fn selectedChecksMatchTheirJSONAndFixOnlyTheChosenGap() {
    for (name, before, after, status, row) in [
        (
            "lint/leadingWhitespace",
            "\n//\n",
            "//\n",
            0,
            r#"{"file":"Test.swift","line":1,"reason":"Files should not contain leading whitespace","rule_id":"leading_whitespace","character":null,"severity":"Warning","type":"Leading Whitespace"}"#,
        ),
        (
            "lint/trailingNewline",
            "let a = 0\n\n\n",
            "let a = 0\n",
            0,
            r#"{"file":"Test.swift","line":3,"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}"#,
        ),
        (
            "format/linebreakAtEndOfFile",
            "let x = 1",
            "let x = 1\n",
            1,
            r#"{"file":"Test.swift","line":1,"reason":"Add empty blank line at end of file.","rule_id":"linebreakAtEndOfFile"}"#,
        ),
        (
            "format/linebreaks",
            "let x = 1\r\n",
            "let x = 1\n",
            1,
            r#"{"file":"Test.swift","line":1,"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"}"#,
        ),
    ] {
        let files = Files::new(&[("Test.swift", before)], None);
        let check = [
            "check",
            "--rule",
            name,
            "--reporter",
            "json",
            "--",
            "Test.swift",
        ];
        let fix = ["fix", "--rule", name, "--", "Test.swift", "Test.swift"];
        let errors = if status == 0 {
            ""
        } else {
            "Source input did not pass lint check.\n"
        };
        assert_eq!(
            selected(&files, &check),
            (status, format!("[{row}]\n"), errors.into()),
            "{name}"
        );
        assert_eq!(files.contents("Test.swift"), before);
        assert_eq!(files.calls(), ["read Test.swift"]);
        assert_eq!(selected(&files, &fix), (0, String::new(), String::new()));
        assert_eq!(files.contents("Test.swift"), after);
        assert_eq!(
            files.calls(),
            [
                "read Test.swift".to_owned(),
                format!("write Test.swift {before} -> {after}")
            ]
        );
        assert_eq!(selected(&files, &check), (0, "[]\n".into(), String::new()));
        assert_eq!(selected(&files, &fix), (0, String::new(), String::new()));
        assert_eq!(files.calls(), ["read Test.swift", "read Test.swift"]);
        assert_eq!(files.contents("Test.swift"), after);
    }
}

#[test]
fn aBatchEmitsOneOrderedArrayWithEscapedNamesAndKeepsTheHighestFailure() {
    let path = "é\\\".swift";
    let files = Files::new(
        &[
            (path, "π\r\n💡\nlet x=1\r"),
            ("empty", ""),
            ("--rule", "// end\r\n"),
        ],
        None,
    );
    let args = [
        "check",
        "--reporter",
        "json",
        "--rule",
        "format/linebreaks",
        "--",
        "empty",
        path,
        "missing",
        path,
        "--rule",
    ];
    let expected = concat!(
        "[",
        r#"{"file":"é\\\".swift","line":1,"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"},"#,
        r#"{"file":"é\\\".swift","line":3,"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"},"#,
        r#"{"file":"--rule","line":1,"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"}"#,
        "]\n"
    );
    assert_eq!(
        selected(&files, &args),
        (2, expected.into(), "missing: error: Missing\n".into())
    );
    assert_eq!(
        files.calls(),
        [
            "read empty",
            "read é\\\".swift",
            "read missing",
            "read --rule"
        ]
    );
    assert_eq!(files.contents(path), "π\r\n💡\nlet x=1\r");
}

#[test]
fn selectedXcodeReportsDistinguishWarningsFromFormatErrors() {
    let files = Files::new(&[("A", "func f() {\r\n}\r\n\r\n"), ("B", "let n=3")], None);
    let lint = "A:3:1: warning: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n";
    let formatError = "B:1:1: error: (linebreakAtEndOfFile) Add empty blank line at end of file.\n";
    for flags in [vec![], vec!["--reporter", "xcode"]] {
        for (rule, path, status, output, errors) in [
            ("lint/trailingNewline", "A", 0, lint, ""),
            ("format/linebreakAtEndOfFile", "B", 1, "", formatError),
        ] {
            let mut args = vec!["check", "--rule", rule];
            args.extend(&flags);
            args.push(path);
            assert_eq!(
                selected(&files, &args),
                (status, output.into(), errors.into())
            );
        }
        assert_eq!(files.calls(), ["read A", "read B"]);
    }
}

#[test]
fn selectedFailuresNeverPublishUnverifiedEditsOrRewriteAnUnrelatedRule() {
    let bad = "let π=1\r\n/*";
    let guarded = "// swiftlint:disable all\nlet n=2";
    let files = Files::new(
        &[
            ("bad", bad),
            ("guarded", guarded),
            ("stale", "let a=0"),
            ("good", "let b=3"),
        ],
        Some("stale"),
    );
    let errors = concat!(
        "bad:2:1: error: Unterminated block comment at byte 10\n",
        "guarded: error: Unsupported rule directive in a comment\n",
        "stale: error: Changed on disk\n"
    );
    assert_eq!(
        selected(
            &files,
            &[
                "fix",
                "--rule",
                "lint/trailingNewline",
                "bad",
                "guarded",
                "stale",
                "good"
            ]
        ),
        (2, String::new(), errors.into())
    );
    assert_eq!(
        files.calls(),
        [
            "read bad",
            "read guarded",
            "read stale",
            "write stale let a=0 -> let a=0\n",
            "read good",
            "write good let b=3 -> let b=3\n"
        ]
    );
    for (name, expected) in [
        ("bad", bad),
        ("guarded", guarded),
        ("stale", "let a=0"),
        ("good", "let b=3\n"),
    ] {
        assert_eq!(files.contents(name), expected);
    }
}

#[test]
fn selectedOutputFailuresStopBeforeTheNextPath() {
    for flags in [
        vec!["check", "--rule", "lint/trailingNewline"],
        vec![
            "check",
            "--rule",
            "format/linebreakAtEndOfFile",
            "--reporter",
            "json",
        ],
        vec!["check", "--rule", "format/linebreakAtEndOfFile"],
    ] {
        for mut blocked in [Closed::duringWrite, Closed::duringFlush] {
            let files = Files::new(&[("A", "let a=1"), ("B", "let b=2")], None);
            let args = flags.iter().copied().chain(["A", "B"]).map(OsString::from);
            let mut other = Vec::new();
            let status = if flags.len() == 3 && flags[2].starts_with("format/") {
                CLI::run(args, &files, &files, &mut other, &mut blocked)
            } else {
                CLI::run(args, &files, &files, &mut blocked, &mut other)
            };
            assert_eq!(status, 2);
            assert!(other.is_empty());
            assert_eq!(files.calls(), ["read A"]);
        }
    }
}

#[test]
fn generatedLineEndingReportsMatchTheOriginalLinesAcrossUnicodeAndMixedEndings() {
    for count in 1..=48 {
        let source = "let π=\"💡\"\r\n// note\n".repeat(count);
        let clean = "let π=\"💡\"\n// note\n".repeat(count);
        let files = Files::new(&[("A", &source)], None);
        let args = ["check", "--rule", "format/linebreaks", "A"];
        let mut expected = String::new();
        for index in 0..count {
            expected.push_str(&format!("A:{}:1: error: (linebreaks) Use specified linebreak character for all linebreaks (CR, LF or CRLF).\n",index*2+1));
        }
        assert_eq!(selected(&files, &args), (1, String::new(), expected));
        assert_eq!(files.contents("A"), source);
        assert_eq!(
            files.run(&["fix", "--rule", "format/linebreaks", "A"]),
            (0, String::new())
        );
        assert_eq!(files.contents("A"), clean);
        assert_eq!(selected(&files, &args), (0, String::new(), String::new()));
    }
}

#[test]
fn selectedJSONFinishesBothStreamsAndNeverPrintsAFalseSuccess() {
    use std::io::{self, Write};
    struct Buffered {
        captured: Vec<u8>,
        count: usize,
        limit: usize,
    }
    impl Write for Buffered {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let amount = bytes.len().min(2);
            self.captured.extend_from_slice(&bytes[..amount]);
            Ok(amount)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.count += 1;
            if self.count == self.limit {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            Ok(())
        }
    }
    let flags = [
        "check",
        "--rule",
        "format/linebreaks",
        "--reporter",
        "json",
        "A",
    ];
    for (source, failOutput, failErrors, status, flushCount, errorCount) in [
        ("\n", 0, 0, 0, 1, 0),
        ("\n", 1, 0, 2, 1, 0),
        ("\r", 2, 0, 2, 2, 0),
        ("\r", 0, 1, 2, 2, 1),
        ("\r", 0, 0, 1, 2, 1),
    ] {
        let files = Files::new(&[("A", source)], None);
        let mut output = Buffered {
            captured: vec![],
            count: 0,
            limit: failOutput,
        };
        let mut errors = Buffered {
            captured: vec![],
            count: 0,
            limit: failErrors,
        };
        assert_eq!(
            CLI::run(
                flags.map(OsString::from),
                &files,
                &files,
                &mut output,
                &mut errors
            ),
            status
        );
        let json = if source == "\n" {
            "[]\n"
        } else {
            concat!(
                r#"[{"file":"A","line":1,"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"}]"#,
                "\n"
            )
        };
        assert_eq!(output.captured, json.as_bytes());
        assert_eq!(output.count, flushCount);
        assert_eq!(errors.count, errorCount);
        let summary = if errorCount == 1 {
            "Source input did not pass lint check.\n"
        } else {
            ""
        };
        assert_eq!(errors.captured, summary.as_bytes());
        assert_eq!(files.calls(), ["read A"]);
    }
}

#[test]
fn aFailedSelectedFixDiagnosticProtectsEveryLaterSource() {
    for mut errors in [Closed::duringFlush, Closed::duringWrite] {
        let files = Files::new(&[("A", "let a=1"), ("B", "let a=2")], Some("A"));
        let args = ["fix", "--rule", "lint/trailingNewline", "A", "B"].map(OsString::from);
        assert_eq!(CLI::run(args, &files, &files, &mut vec![], &mut errors), 2);
        assert_eq!(files.calls(), ["read A", "write A let a=1 -> let a=1\n"]);
        assert_eq!(files.contents("A"), "let a=1");
        assert_eq!(files.contents("B"), "let a=2");
    }
}

#[test]
fn aRejectedInputStillClosesTheJSONReportAndPreservesEveryByte() {
    for (text, reason) in [
        (
            "let π = \"",
            "error.swift:1:10: error: Unterminated string at byte 9\n",
        ),
        (
            "// swiftformat:disable all\r\nx\r\n",
            "error.swift: error: Unsupported rule directive in a comment\n",
        ),
        (
            "let r = /\"\"\"/\r\n// swiftformat:disable all\r\nlet s = /\"\"\"/\r\n",
            "error.swift: error: Ambiguous rule directive after a slash\n",
        ),
    ] {
        let files = Files::new(&[("error.swift", text), ("ok.swift", "// hello\n")], None);
        let arguments = [
            "check",
            "--reporter",
            "json",
            "--rule",
            "format/linebreaks",
            "error.swift",
            "ok.swift",
        ];
        assert_eq!(
            selected(&files, &arguments),
            (2, "[]\n".into(), reason.into())
        );
        assert_eq!(files.calls(), ["read error.swift", "read ok.swift"]);
        assert_eq!(files.contents("error.swift"), text);
        assert_eq!(
            selected(
                &files,
                &["fix", "--rule", "format/linebreaks", "error.swift"]
            ),
            (2, String::new(), reason.into())
        );
        assert_eq!(files.calls(), ["read error.swift"]);
        assert_eq!(files.contents("error.swift"), text);
    }
}

#[test]
fn aSelectedBatchUsesLiteralOptionPathsAndContinuesAfterCleanFiles() {
    let files = Files::new(
        &[
            ("--rule", "let x=1\n"),
            ("--reporter", "let y=1"),
            ("--", "let z=1\n"),
        ],
        None,
    );
    let flags = [
        "check",
        "--rule",
        "lint/trailingNewline",
        "--",
        "--rule",
        "--reporter",
        "--",
        "--reporter",
    ];
    assert_eq!(selected(&files,&flags), (0,"--reporter:1:1: warning: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n".into(),String::new()));
    assert_eq!(files.calls(), ["read --rule", "read --reporter", "read --"]);
    assert_eq!(files.contents("--reporter"), "let y=1");
    assert_eq!(
        selected(
            &files,
            &["fix", "--rule", "lint/trailingNewline", "--", "--reporter"]
        ),
        (0, String::new(), String::new())
    );
    assert_eq!(
        files.calls(),
        ["read --reporter", "write --reporter let y=1 -> let y=1\n"]
    );
    assert_eq!(selected(&files, &flags), (0, String::new(), String::new()));
}

#[test]
fn invalidSelectionsKeepReadableSourcesUntouched() {
    use std::os::unix::ffi::OsStringExt;

    let files = Files::new(&[("A", "let a=1")], None);
    let name = "lint/trailingNewline";
    let usage = "Expected one check reporter, xcode or json.";
    for (arguments, reason) in [
        (
            vec!["fix", "--rule", name, "--reporter", "json", "A"],
            usage,
        ),
        (
            vec![
                "check",
                "--reporter",
                "xcode",
                "--reporter",
                "json",
                "--rule",
                name,
                "A",
            ],
            usage,
        ),
        (
            vec!["check", "--reporter", "xcode", "A"],
            "A reporter requires an explicit rule.",
        ),
        (
            vec!["check", "--rule", name, "A", "--reporter", "json"],
            "Place -- before paths that start with a dash.",
        ),
        (
            vec!["fix", "--rule", name, "--rule", "format/linebreaks", "A"],
            "Expected a single rule.",
        ),
        (
            vec!["fix", "--rule", name, "A", "bad\rname"],
            "Expected a nonempty path without control characters.",
        ),
    ] {
        let (status, output, errors) = selected(&files, &arguments);
        assert_eq!((status, output), (2, String::new()), "{arguments:?}");
        assert!(
            errors.starts_with(&format!("sift: error: {reason}\nUsage: ")),
            "{errors}"
        );
        assert!(files.calls().is_empty());
        assert_eq!(files.contents("A"), "let a=1");
    }
    for byte in 128..=255 {
        let arguments = [
            "fix".into(),
            "--rule".into(),
            name.into(),
            "A".into(),
            OsString::from_vec(vec![byte]),
        ];
        let mut output = vec![];
        let mut errors = vec![];
        assert_eq!(
            CLI::run(arguments, &files, &files, &mut output, &mut errors),
            2
        );
        assert!(output.is_empty());
        assert!(errors.starts_with(b"sift: error: Arguments must use UTF-8.\nUsage: "));
        assert!(files.calls().is_empty());
        assert_eq!(files.contents("A"), "let a=1");
    }
}

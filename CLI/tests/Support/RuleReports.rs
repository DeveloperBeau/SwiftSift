#[path = "LineReports.rs"]
mod LineReports;

use super::{Closed, Files, OsString, selected};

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

#[test]
fn lexicalChecksPreserveQuotedNamesExpressionsAndContinuationsOnDisk() {
    for (source, corrected) in [
        (
            "let r = ##/\r\n  a/#\r  π \"\"\" // swiftformat:disable\r\n  /##\r\n",
            "let r = ##/\n  a/#\n  π \"\"\" // swiftformat:disable\n  /##\n",
        ),
        (
            "let r = #/try! a as! T fallthrough/# as! Any\r\n",
            "let r = #/try! a as! T fallthrough/# as! Any\n",
        ),
        (
            "let s = \"\\(S().in /+/ y) \\(x! -/+/ y) \\(/a\t/ b)\"\r\n",
            "let s = \"\\(S().in /+/ y) \\(x! -/+/ y) \\(/a\t/ b)\"\n",
        ),
        (
            "let `self` = \"\\(array[0])\"\r\n",
            "let `self` = \"\\(array[0])\"\n",
        ),
        (
            "let x = \"\"\"\r\n  a\\  \r\n  b\r  \\(n / 2)\r\n  \"\"\"\r",
            "let x = \"\"\"\n  a\\  \n  b\n  \\(n / 2)\n  \"\"\"\n",
        ),
        (
            "let x = #\"\"\"\r  \\#(foo(\"π\"))\r  hello\r\n  world\r  \"\"\"#",
            "let x = #\"\"\"\n  \\#(foo(\"π\"))\n  hello\n  world\n  \"\"\"#",
        ),
        (
            "let x = \"\"\"\r\n  \\(a // )\r\n  + b)\r\n  \"\"\"",
            "let x = \"\"\"\n  \\(a // )\n  + b)\n  \"\"\"",
        ),
    ] {
        let files = Files::new(&[("A", source)], None);
        let fix = ["fix", "--rule", "format/linebreaks", "A"];
        let check = ["check", "--rule", "format/linebreaks", "A"];
        let (status, output, errors) = selected(&files, &check);
        assert_eq!((status, output), (1, String::new()), "{errors}");
        assert!(errors.starts_with("A:1:1: error: (linebreaks) "));
        assert_eq!(files.contents("A"), source);
        assert_eq!(files.calls(), ["read A"]);
        assert_eq!(files.run(&fix), (0, String::new()));
        assert_eq!(
            files.calls(),
            ["read A", &format!("write A {source} -> {corrected}")]
        );
        assert_eq!(files.contents("A"), corrected);
        assert_eq!(selected(&files, &check), (0, String::new(), String::new()));
        assert_eq!(files.run(&fix), (0, String::new()));
        assert_eq!(files.calls(), ["read A", "read A"]);
        let changed = Files::new(&[("A", source)], Some("A"));
        let (status, errors) = changed.run(&fix);
        assert_eq!(status, 2);
        assert!(errors.contains("Changed on disk"));
        assert_eq!(changed.contents("A"), source);
        assert_eq!(
            changed.calls(),
            ["read A", &format!("write A {source} -> {corrected}")]
        );
    }
}

#[test]
fn interpolationExposesRealDirectivesButKeepsQuotedMarkersAsData() {
    for (name, marker) in [
        ("lint/trailingNewline", "swiftlint:"),
        ("format/linebreakAtEndOfFile", "swiftformat:"),
    ] {
        for count in 0..=12 {
            let hashes = "#".repeat(count);
            let text = format!("let x = {hashes}\"\\{hashes}(");
            let closing = format!(")\"{hashes}");
            let candidate = format!("{text}f(/* {marker}disable all */1){closing}");
            let literal = format!("{text}f(\"/* {marker}disable all */\"){closing}");
            let ignored = format!("{text}`// {marker}disable`{closing}");
            let other = format!("{text}f(/* unrelated */1){closing}");
            let files = Files::new(
                &[
                    ("bad", &candidate),
                    ("text", &literal),
                    ("name", &ignored),
                    ("other", &other),
                ],
                None,
            );
            for (path, source) in [("text", &literal), ("name", &ignored), ("other", &other)] {
                for mode in ["check", "fix"] {
                    let (status, out, errors) = selected(&files, &[mode, "--rule", name, "bad"]);
                    assert_eq!((status, out), (2, String::new()));
                    assert!(
                        errors.contains("Unsupported rule directive in a comment"),
                        "{errors}"
                    );
                    assert_eq!(files.calls(), ["read bad"]);
                    assert_eq!(files.contents("bad"), candidate);
                }
                assert_eq!(
                    files.run(&["fix", "--rule", name, path]),
                    (0, String::new())
                );
                assert_eq!(files.contents(path), format!("{source}\n"));
                assert_eq!(
                    files.calls(),
                    [
                        format!("read {path}"),
                        format!("write {path} {source} -> {source}\n")
                    ]
                );
            }
        }
    }
}

#[test]
fn selectedSyntaxErrorsKeepTheOriginalLineColumnAndSourceBytes() {
    for (source, expected) in [
        (
            "let π=1\r\nlet x = \"\\(x +/a)b/)\"",
            "A:2:14: error: Ambiguous interpolation slash at byte 23\n",
        ),
        (
            "let π=1\r\nlet x = \"\\([1)\"",
            "A:2:14: error: Mismatched interpolation delimiter at byte 23\n",
        ),
        (
            "let π=1\r\nlet `bad",
            "A:2:5: error: Unterminated backtick identifier at byte 14\n",
        ),
        (
            "let π=1\r\nlet x = \"\"\"\r\n   x\r\n b\r\n  \"\"\"",
            "A:4:1: error: Invalid multiline indentation at byte 29\n",
        ),
    ] {
        let files = Files::new(&[("A", source)], None);
        for mode in ["check", "fix"] {
            assert_eq!(
                selected(&files, &[mode, "--rule", "format/linebreaks", "A"]),
                (2, String::new(), expected.into())
            );
            assert_eq!(files.calls(), ["read A"]);
            assert_eq!(files.contents("A"), source);
        }
    }
}

#[test]
fn declarationChecksStillRejectUnsupportedQuotedSourceWithoutChangingEarlierLines() {
    for (suffix, reason) in [
        ("let `self`=2", "Unsupported backtick identifier"),
        ("let x=\"\\(v)\"", "Unsupported interpolation"),
        (
            "let s=\"\"\"\na\\\nb\n\"\"\"",
            "Unsupported line continuation",
        ),
    ] {
        let source = format!("let x=1\n{suffix}");
        let files = Files::new(&[("A", &source)], None);
        for mode in ["check", "fix"] {
            let (status, errors) = files.run(&[mode, "A"]);
            assert_eq!(status, 2);
            assert!(errors.contains(reason), "{errors}");
            assert_eq!(files.calls(), ["read A"]);
            assert_eq!(files.contents("A"), source);
        }
    }
}

#[test]
fn nativeKeywordReportsMatchTheTriggerControlAndReadOnlyFix() {
    for (rule, source, control, status, line, row) in [
        (
            "lint/forceCast",
            "NSNumber() as! Int\n",
            "NSNumber() as? Int\n",
            2,
            "A:1:12: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
            r#"{"file":"A","line":1,"reason":"Force casts should be avoided","rule_id":"force_cast","character":12,"severity":"Error","type":"Force Cast"}"#,
        ),
        (
            "lint/forceTry",
            "func a() throws {}\ntry! a()\n",
            "func a() throws {}\ndo {\n  try a()\n} catch {}\n",
            2,
            "A:2:1: error: Force Try Violation: Force tries should be avoided (force_try)\n",
            r#"{"file":"A","line":2,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Error","type":"Force Try"}"#,
        ),
        (
            "lint/fallthrough",
            "switch foo {\ncase .bar:\n  fallthrough\ncase .bar2:\n  something()\n}\n",
            "switch foo {\ncase .bar, .bar2, .bar3:\n  something()\n}\n",
            0,
            "A:3:3: warning: Fallthrough Violation: Fallthrough should be avoided (fallthrough)\n",
            r#"{"file":"A","line":3,"reason":"Fallthrough should be avoided","rule_id":"fallthrough","character":3,"severity":"Warning","type":"Fallthrough"}"#,
        ),
    ] {
        for (input, code, text, json) in [
            (source, status, line, row),
            (control, 0, "", ""),
            (source, status, line, row),
        ] {
            let files = Files::new(&[("A", input)], Some("A"));
            assert_eq!(
                selected(&files, &["check", "--rule", rule, "A"]),
                (code, text.into(), String::new())
            );
            assert_eq!(
                selected(
                    &files,
                    &["check", "--reporter", "json", "--rule", rule, "--", "A"]
                ),
                (code, format!("[{json}]\n"), String::new())
            );
            for _ in 0..2 {
                assert_eq!(
                    selected(&files, &["fix", "--rule", rule, "--", "A", "A"]),
                    (0, String::new(), String::new())
                );
                assert_eq!(files.contents("A"), input);
            }
            assert_eq!(files.calls(), ["read A"; 4]);
        }
    }
}

#[test]
fn xcodeUsesPhysicalBytePositionsAndLintJSONUsesUTF16Units() {
    let source = "\u{feff}π💡; try! a()\r\n\ttry! b(); try! c()\n";
    let files = Files::new(&[("A", source), ("B", "try! d()"), ("C", "try? e()")], None);
    let xcode = concat!(
        "A:1:12: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        "A:2:2: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        "A:2:12: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        "B:1:1: error: Force Try Violation: Force tries should be avoided (force_try)\n"
    );
    let json = concat!(
        r#"[{"file":"A","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":6,"severity":"Error","type":"Force Try"},"#,
        r#"{"file":"A","line":3,"reason":"Force tries should be avoided","rule_id":"force_try","character":2,"severity":"Error","type":"Force Try"},"#,
        r#"{"file":"A","line":3,"reason":"Force tries should be avoided","rule_id":"force_try","character":12,"severity":"Error","type":"Force Try"},"#,
        r#"{"file":"B","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Error","type":"Force Try"}]"#,
        "\n"
    );
    for (reporter, expected) in [("xcode", xcode), ("json", json), ("xcode", xcode)] {
        let flags = [
            "check",
            "--rule",
            "lint/forceTry",
            "--reporter",
            reporter,
            "A",
            "B",
            "C",
        ];
        assert_eq!(
            selected(&files, &flags),
            (2, expected.into(), String::new())
        );
        assert_eq!(files.calls(), ["read A", "read B", "read C"]);
        assert_eq!(files.contents("A"), source);
    }
}

#[test]
fn declarationsLabelsAndQuotedKeywordsCannotProduceFalseReports() {
    let inert = [
        "// try! foo() as! T fallthrough\n",
        "/* try! /* fallthrough */ a as! Int */",
        "let text = \"try! f() as! T fallthrough\"",
        "let text = #\"\\(try! f() as! T) fallthrough\"#",
        "let r = /try! foo as! T fallthrough/",
        "let x = a.try!; let y = a.as!; a.fallthrough()",
        "let x = a. /* */ try!; a?.fallthrough; a. /* */ as! T",
        "let x = \u{60}try\u{60}!; let y = \u{60}as\u{60}!; \u{60}fallthrough\u{60}",
        "struct S { func f(fallthrough: Int) {} }",
        "enum E { case fallthrough, value, fallthrough }",
        "func f(_ fallthrough: Int) {}",
        "func f<T>(fallthrough value: T) {}",
        "func f<T: Collection>(a: T, fallthrough value: T) {}",
        "struct S { init?<T>(fallthrough value: T) {} }",
        "struct S { init!(fallthrough value: Int) {} }",
        "struct S { subscript<T>(fallthrough value: T) -> Int { 0 } }",
        "func call(_ a: () -> Void, fallthrough body: () -> Void) {}",
        "func f() { call {} fallthrough: {} }",
        "typealias Pair = (fallthrough: Int, other: Int)",
        "enum S { case a(fallthrough: Int) }",
        "f(a: 0, fallthrough /* note */: 1)",
        "x[fallthrough: 1]",
        "let pair = (fallthrough: 1, value: 2)",
        "let label = #selector(A.f(fallthrough:))",
        "let fallthrough = 0; var x = 1, fallthrough = 0",
        "let x = try? f() as? Int",
        "try !a(); try/* name */!f(); x as ! T; x as\n! T",
    ];
    for name in ["lint/forceTry", "lint/forceCast", "lint/fallthrough"] {
        for source in inert {
            let files = Files::new(&[("A", source)], None);
            assert_eq!(
                selected(
                    &files,
                    &["check", "--rule", name, "--reporter", "json", "A"]
                ),
                (0, "[]\n".into(), String::new()),
                "{name} {source}"
            );
            assert_eq!(files.calls(), ["read A"]);
        }
    }
}

#[test]
fn realExpressionsInsideStringInterpolationClosuresAndCallsStayVisible() {
    for (rule, source, expected) in [
        (
            "lint/forceTry",
            "let s = \"\\(try! f())\"",
            "A:1:12: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        ),
        (
            "lint/forceCast",
            "let s = #\"\\#(π as! T)\"#",
            "A:1:17: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
        ),
        (
            "lint/forceTry",
            "func f(x: Int = try! read()) {}",
            "A:1:17: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        ),
        (
            "lint/forceCast",
            "let t = x.map { $0 as! T }",
            "A:1:20: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
        ),
        (
            "lint/forceTry",
            "f(value: try! await read())",
            "A:1:10: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        ),
        (
            "lint/fallthrough",
            "enum E { case a\nfunc f(){ switch self { case .a: fallthrough\ndefault: break } } }",
            "A:2:34: warning: Fallthrough Violation: Fallthrough should be avoided (fallthrough)\n",
        ),
    ] {
        let files = Files::new(&[("A", source)], None);
        let status = if rule == "lint/fallthrough" { 0 } else { 2 };
        assert_eq!(
            selected(&files, &["check", "--rule", rule, "A"]),
            (status, expected.into(), String::new()),
            "{source}"
        );
    }
}

#[test]
fn aFailedReadOnlyFixStillChecksTheNextPathAndNeverRequestsAWrite() {
    for name in ["lint/forceCast", "lint/forceTry", "lint/fallthrough"] {
        let original = "try! f() as! T\nfallthrough";
        let files = Files::new(
            &[
                ("A", original),
                ("B", "/*"),
                ("C", "// swiftlint:disable all"),
            ],
            Some("A"),
        );
        let expected = concat!(
            "B:1:1: error: Unterminated block comment at byte 0\n",
            "C: error: Unsupported rule directive in a comment\n"
        );
        assert_eq!(
            selected(&files, &["fix", "--rule", name, "B", "A", "C", "A"]),
            (2, String::new(), expected.into())
        );
        assert_eq!(files.calls(), ["read B", "read A", "read C"]);
        assert_eq!(files.contents("A"), original);
        assert_eq!(files.contents("B"), "/*");
    }
}

#[test]
fn generatedCommentAndQuoteBoundariesEmitEachRealKeywordExactlyOnce() {
    for index in 0..512 {
        let padding = " ".repeat(index % 41);
        let head = [
            "// try! a() as! T fallthrough\n",
            "/* try! b() as! U fallthrough */\n",
            "let v = \"try! f() as! T fallthrough\"\n",
            "let v = /try! x as! T fallthrough/\n",
        ][index % 4];
        for (name, hit, clean, offset, label, status) in [
            (
                "lint/forceTry",
                "try! f()",
                "try? f()",
                1,
                "error: Force Try Violation: Force tries should be avoided (force_try)",
                2,
            ),
            (
                "lint/forceCast",
                "x as! T",
                "x as? T",
                3,
                "error: Force Cast Violation: Force casts should be avoided (force_cast)",
                2,
            ),
            (
                "lint/fallthrough",
                "fallthrough",
                "x.fallthrough",
                1,
                "warning: Fallthrough Violation: Fallthrough should be avoided (fallthrough)",
                0,
            ),
        ] {
            let trigger = format!("{head}{padding}{hit}\n");
            let control = format!("{head}{padding}{clean}\n");
            let files = Files::new(&[("A", &trigger), ("B", &control), ("C", &trigger)], None);
            let column = offset + index % 41;
            let expected = format!("A:2:{column}: {label}\nC:2:{column}: {label}\n");
            assert_eq!(
                selected(&files, &["check", "--rule", name, "A", "B", "C"]),
                (status, expected, String::new())
            );
            assert_eq!(files.calls(), ["read A", "read B", "read C"]);
            assert_eq!(files.contents("B"), control);
        }
    }
}

#[test]
fn laterConditionsAndExplicitInitializersKeepTheirOwnForcedAttempts() {
    for (source, first, second) in [
        ("if try! f(), try! g() {}", 4, 14),
        ("guard try! f(), try! g() else { return }", 7, 17),
        ("while try! f(), try! g() { break }", 7, 17),
        ("let x = [try! f(), try! g()]", 10, 20),
        ("T.init(try! f(), try! g())", 8, 18),
        ("let pair = (try! f(), try! g())", 13, 23),
        ("let x = try! f() ? try! g() : nil", 9, 20),
    ] {
        let files = Files::new(&[("A", source)], None);
        let details = "error: Force Try Violation: Force tries should be avoided (force_try)";
        let expected = format!("A:1:{first}: {details}\nA:1:{second}: {details}\n");
        assert_eq!(
            selected(&files, &["check", "--rule", "lint/forceTry", "A"]),
            (2, expected, String::new()),
            "{source}"
        );
    }
}

#[test]
fn postfixValuesAndClosedMembersRetainTheCastThatFollowsThem() {
    for (source, column) in [
        ("2~~~ as! Int", 6),
        ("(2)+++ as! Int", 8),
        ("1... as! Any", 6),
        ("T().as as! Any", 8),
        ("T().try as! Any", 9),
        ("\u{60}as\u{60} as! Any", 6),
        ("[1][0] as! Int", 8),
        ("f() as! T", 5),
        ("/try! x/ as! Any", 10),
        ("a/* gap */as! Int", 11),
    ] {
        let files = Files::new(&[("A", source)], None);
        let expected = format!(
            "A:1:{column}: error: Force Cast Violation: Force casts should be avoided (force_cast)\n"
        );
        assert_eq!(
            selected(&files, &["check", "--rule", "lint/forceCast", "A"]),
            (2, expected, String::new()),
            "{source}"
        );
        assert_eq!(files.calls(), ["read A"]);
    }
}

#[test]
fn aFailedKeywordStreamDoesNotReadTheFollowingSource() {
    for (rule, trigger) in [
        ("lint/forceTry", "try! f()"),
        ("lint/forceCast", "x as! Int"),
        ("lint/fallthrough", "fallthrough"),
    ] {
        for reporter in ["xcode", "json"] {
            for mut blocked in [Closed::duringWrite, Closed::duringFlush] {
                let files = Files::new(&[("A", trigger), ("B", trigger)], None);
                let args =
                    ["check", "--rule", rule, "--reporter", reporter, "A", "B"].map(OsString::from);
                let mut errors = Vec::new();
                assert_eq!(CLI::run(args, &files, &files, &mut blocked, &mut errors), 2);
                assert!(errors.is_empty());
                assert_eq!(files.calls(), ["read A"]);
                assert_eq!(files.contents("A"), trigger);
            }
        }
    }
}

fn expectKeyword(source: &str, name: &str, expected: Option<(usize, usize)>) {
    let (status, detail) = match name {
        "forceTry" => (
            2,
            "error: Force Try Violation: Force tries should be avoided (force_try)",
        ),
        "forceCast" => (
            2,
            "error: Force Cast Violation: Force casts should be avoided (force_cast)",
        ),
        "fallthrough" => (
            0,
            "warning: Fallthrough Violation: Fallthrough should be avoided (fallthrough)",
        ),
        _ => unreachable!(),
    };
    let files = Files::new(&[("A", source)], None);
    let (status, text) = if let Some((line, column)) = expected {
        (status, format!("A:{line}:{column}: {detail}\n"))
    } else {
        (0, String::new())
    };
    let rule = format!("lint/{name}");
    assert_eq!(
        selected(&files, &["check", "--rule", &rule, "A"]),
        (status, text, String::new()),
        "{name} {source:?}"
    );
    assert_eq!(files.calls(), ["read A"]);
    assert_eq!(files.contents("A"), source);
}

#[test]
fn typeNamesLabelsAndConditionalBindingsKeepExecutableBodiesVisible() {
    for name in [
        "class",
        "protocol",
        "enum",
        "actor",
        "extension",
        "struct",
        "init",
        "subscript",
        "func",
        "for",
        "case",
        "var",
        "let",
        "as",
        "try",
        "fallthrough",
    ] {
        let typed = format!("func f({name} value: Any) -> Int {{ value as! Int }}");
        let closure = format!("f({name}: 1) {{ try! g() }}");
        let body = format!("func f({name} value: Int) -> Int {{ try! g() }}");
        expectKeyword(&typed, "forceCast", Some((1, 36 + name.len())));
        expectKeyword(&closure, "forceTry", Some((1, 10 + name.len())));
        expectKeyword(&body, "forceTry", Some((1, 30 + name.len())));
    }
    for (source, rule, column) in [
        (
            "func f(_ actor: Any) { if actor is String { try! g() } }",
            "forceTry",
            45,
        ),
        (
            "func f(_ actor: Any, x: Int) { switch x { case 0: if actor is Int { fallthrough }; default: break } }",
            "fallthrough",
            69,
        ),
        ("actor A { let value = try! read() }", "forceTry", 23),
        ("struct S { let value = x as! T }", "forceCast", 26),
        (
            "class T { class func f() -> Int { try! g() } }",
            "forceTry",
            35,
        ),
        (
            "enum E { case x; func f() -> Int { try! g() } }",
            "forceTry",
            36,
        ),
        (
            "enum Generic<T> { case a(T); func f() { switch self { case .a: fallthrough; default: break } } }",
            "fallthrough",
            64,
        ),
        ("let a = [1].map { value in try! g() }", "forceTry", 28),
        ("for x in try! values() {}", "forceTry", 10),
        ("let y = [0: try! g()]", "forceTry", 13),
        (
            "struct S {} ; switch n { case 0: fallthrough; default: break }",
            "fallthrough",
            34,
        ),
        ("let r = value.let as! T", "forceCast", 19),
        ("S().as as! Int", "forceCast", 8),
        ("A().subscript(try! g())", "forceTry", 15),
        ("if let try! f()", "forceTry", 8),
        ("guard var try! f()", "forceTry", 11),
        ("while let try! f()", "forceTry", 11),
        ("case var try! f()", "forceTry", 10),
        ("if let fallthrough", "fallthrough", 8),
        ("case let fallthrough", "fallthrough", 10),
    ] {
        expectKeyword(source, rule, Some((1, column)));
    }
}

#[test]
fn aMemberListIsNotAStatementListAndADotStopsAtTheNextLine() {
    for header in [
        "class T",
        "actor A",
        "actor A: P",
        "actor A<T>",
        "extension A",
        "enum E",
        "protocol P",
        "struct S",
    ] {
        for (name, code) in [
            ("forceTry", "try! g()"),
            ("forceCast", "value as! T"),
            ("fallthrough", "fallthrough"),
        ] {
            expectKeyword(&format!("{header} {{ {code}"), name, None);
        }
    }
    for (name, code) in [
        ("forceTry", "try! g()"),
        ("forceCast", "as! T"),
        ("fallthrough", "fallthrough"),
    ] {
        for gap in ["\n", "\r", "\r\n"] {
            expectKeyword(&format!("object. /*word*/ {code}"), name, None);
            expectKeyword(&format!("object.{gap}{code}"), name, Some((2, 1)));
            expectKeyword(&format!("object. /*{gap}*/ {code}"), name, Some((2, 4)));
            expectKeyword(&format!("object{gap}.{code}"), name, None);
        }
    }
    for source in [
        "enum E { case try! f()",
        "enum E { case a, try! f()",
        "func foo(try! f()",
        "init(try! f()",
        "subscript(try! f()",
        "func f() -> try! f()",
        "as try! f()",
        "subscript try! f()",
    ] {
        expectKeyword(source, "forceTry", None);
    }
    for source in [
        "x...as! T",
        "a/as! T",
        "as! T",
        "return as! T",
        "subscript as! T",
        "try as! T",
    ] {
        expectKeyword(source, "forceCast", None);
    }
}

#[test]
fn compilationConditionsCannotLeakAcrossTheBranchBoundary() {
    for first in ["#if", "#elseif"] {
        for gap in ["\r", "\n", "\r\n"] {
            let body = format!("{first} flag && fallthrough{gap}fallthrough{gap}#endif");
            expectKeyword(&body, "fallthrough", Some((2, 1)));
            let later = format!("{first} flag{gap}as! Int{gap}#endif");
            expectKeyword(&later, "forceCast", None);
            let earlier = format!("{first} flag{gap}v as! Int{gap}#endif");
            expectKeyword(&earlier, "forceCast", Some((2, 3)));
        }
    }
}

#[test]
fn errorLevelFindingsAndReadFailuresCoexistInOneCompleteReport() {
    let files = Files::new(
        &[
            ("a", "try! f()\n"),
            ("b", "/*"),
            ("c", "try? x()"),
            ("d", "  try! y()"),
        ],
        None,
    );
    let report = concat!(
        r#"[{"file":"a","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Error","type":"Force Try"},"#,
        r#"{"file":"d","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":3,"severity":"Error","type":"Force Try"}]"#,
        "\n"
    );
    let errors = "b:1:1: error: Unterminated block comment at byte 0\nmissing: error: Missing\n";
    let args = [
        "check",
        "--rule",
        "lint/forceTry",
        "--reporter",
        "json",
        "a",
        "b",
        "a",
        "c",
        "missing",
        "d",
    ];
    assert_eq!(selected(&files, &args), (2, report.into(), errors.into()));
    assert_eq!(
        files.calls(),
        ["read a", "read b", "read c", "read missing", "read d"]
    );
}

#[test]
fn recordsUseBoundedChunksAndStopAtAnInterruptedChunk() {
    use std::io::{self, Write};

    #[derive(Default)]
    struct Capture {
        parts: Vec<Vec<u8>>,
        attempts: usize,
        failAt: usize,
        flushes: usize,
    }

    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.attempts += 1;
            if self.failAt == self.attempts {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.parts.push(bytes.to_vec());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    let first = ":1:1: error: Force Try Violation: Force tries should be avoided (force_try)\n";
    let second = ":2:1: error: Force Try Violation: Force tries should be avoided (force_try)\n";
    for width in [16_383, 16_384, 16_385, 16_384, 8191] {
        let path = "a".repeat(width - first.len());
        let files = Files::new(&[(&path, "try! a()\ntry! b()")], None);
        let mut output = Capture::default();
        let args = ["check", "--rule", "lint/forceTry", &path].map(OsString::from);
        assert_eq!(CLI::run(args, &files, &files, &mut output, &mut vec![]), 2);
        assert_eq!(output.parts.len(), if width < 16_384 { 1 } else { 2 });
        assert_eq!(
            output.parts.concat(),
            format!("{path}{first}{path}{second}").as_bytes()
        );
        assert_eq!(output.flushes, 1);
        assert_eq!(files.calls(), [format!("read {path}")]);
    }

    let source = "try! f()\n".repeat(504);
    let expected: Vec<String> = (1..=504).map(|line|format!(
        r#"{{"file":"a\"\\π","line":{line},"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Error","type":"Force Try"}}"#
    )).collect();
    let json = format!("[{}]\n", expected.join(","));
    for failAt in [0, 1, 2, 3, 0] {
        let files = Files::new(&[("a\"\\π", &source), ("B", "try? ok()")], None);
        let mut output = Capture {
            failAt,
            ..Capture::default()
        };
        let args = [
            "check",
            "--rule",
            "lint/forceTry",
            "--reporter",
            "json",
            "a\"\\π",
            "B",
        ]
        .map(OsString::from);
        let mut errors = Vec::new();
        assert_eq!(CLI::run(args, &files, &files, &mut output, &mut errors), 2);
        assert!(errors.is_empty());
        for part in &output.parts {
            assert!(part.len() <= 16_384 + 160);
        }
        if failAt == 0 {
            assert_eq!(output.parts.concat(), json.as_bytes());
            assert_eq!(output.flushes, 2);
            assert_eq!(files.calls(), ["read a\"\\π", "read B"]);
        } else {
            assert_eq!(output.attempts, failAt);
            assert_eq!(output.parts.len(), failAt - 1);
            assert!(json.as_bytes().starts_with(&output.parts.concat()));
            assert_eq!(output.flushes, 0);
            assert_eq!(files.calls(), ["read a\"\\π"]);
        }
        assert_eq!(files.contents("a\"\\π"), source);
    }
}

#[test]
fn anActorValueCannotTurnTheFollowingStatementIntoAMemberList() {
    for (source, rule, line, column) in [
        (
            "func g() throws {}\nfunc f(_ actor: Int?) { guard let actor else { try! g(); return }; _ = actor }",
            "forceTry",
            2,
            48,
        ),
        (
            "func f(_ actor: Int) { actor\nif true { try! Task.checkCancellation() } }",
            "forceTry",
            2,
            11,
        ),
        (
            "func f(_ actor: Int) { actor\ndo { try! Task.checkCancellation() } }",
            "forceTry",
            2,
            6,
        ),
        (
            "func f(_ actor: Int) { actor\ndefer { try! Task.checkCancellation() } }",
            "forceTry",
            2,
            9,
        ),
        (
            "func f(_ actor: Int) { actor\nrepeat { try! Task.checkCancellation() } while false }",
            "forceTry",
            2,
            10,
        ),
        (
            "func f(_ actor: Int) { _ = actor\nTask { try! Task.checkCancellation() } }",
            "forceTry",
            2,
            8,
        ),
        (
            "func f(_ actor: Int) {\n let x =\n actor\n Task { try! Task.checkCancellation() }\n _ = x }",
            "forceTry",
            4,
            9,
        ),
        (
            "func f(_ actor: Bool, _ v: Any) {\n  guard actor else { v as! Int; return }\n}",
            "forceCast",
            2,
            24,
        ),
        (
            "func f(_ actor: Bool, x: Int) { switch x { case 0: guard actor else { fallthrough }; print(1)\ndefault: break } }",
            "fallthrough",
            1,
            71,
        ),
        (
            "func f(_ actor: Int, _ x: Int) {\n _ = actor\n loop: switch x {\n case 0: fallthrough\n default: break }\n}",
            "fallthrough",
            4,
            10,
        ),
        (
            "func f(_ actor: Int, _ x: Int, _ flag: Bool) {\n switch x {\n case 0: _ = actor\n default:\n  if flag { try! Task.checkCancellation() }\n }\n}",
            "forceTry",
            5,
            13,
        ),
        (
            "actor\nA { func f(){ try! Task.checkCancellation() } }",
            "forceTry",
            2,
            15,
        ),
    ] {
        expectKeyword(source, rule, Some((line, column)));
    }
    for header in [
        "actor\nA",
        "public actor A",
        "struct X {}\nactor A",
        "f()\nactor A",
    ] {
        expectKeyword(&format!("{header} {{ fallthrough"), "fallthrough", None);
    }
}

#[test]
fn scopedImportsNeverClaimTheNextExecutableBlock() {
    for header in [
        "struct Foundation.URL",
        "class Foundation.JSONDecoder",
        "enum Foundation.ComparisonResult",
        "protocol Swift.Sequence",
    ] {
        for gap in [" ", "  ", " /* name */ ", "\t"] {
            let start = format!("import{gap}{header}\n");
            expectKeyword(
                &format!("{start}if CommandLine.argc > 0 {{ try! Task.checkCancellation() }}"),
                "forceTry",
                Some((2, 27)),
            );
            expectKeyword(
                &format!(
                    "{start}switch CommandLine.argc {{ case 0: fallthrough\ndefault: break }}"
                ),
                "fallthrough",
                Some((2, 35)),
            );
            expectKeyword(
                &format!("{start}if flag {{ v as! Int }}"),
                "forceCast",
                Some((2, 13)),
            );
            expectKeyword(&format!("{start}struct T {{ v as! Int"), "forceCast", None);
        }
    }
}

#[test]
fn attributedArgumentLabelsDoNotHideTransfersInTheBody() {
    let builder = "@resultBuilder struct B { static func buildBlock(_ x: Int) -> Int { x } }\n";
    for signature in [
        "func f(@B fallthrough body: () -> Int) {}",
        "struct S { init(@B fallthrough body: () -> Int) {} }",
        "func f<T>(_: T, @B fallthrough body: () -> Int) {}",
        "func f(@B fallthrough: () -> Int) {}",
    ] {
        expectKeyword(&format!("{builder}{signature}"), "fallthrough", None);
    }
    let body = "func f(@B fallthrough body: () -> Int) { switch body() { case 0: fallthrough\ndefault: break } }";
    expectKeyword(&format!("{builder}{body}"), "fallthrough", Some((2, 66)));
    expectKeyword(
        "f({ switch n { case 0: fallthrough\ndefault: break } })",
        "fallthrough",
        Some((1, 24)),
    );
}

#[test]
fn onlyConditionalMemberAccessCarriesAnOperandAcrossEndif() {
    for gap in ["\r", "\n", "\r\n"] {
        for (source, line) in [
            ("let y = V()\n#if true\n .a()\n#endif\n as! Int", 5),
            ("v\n#if A\n .a\n#else\n .b\n#endif\n as! Int", 7),
            ("v\n#if A\n .a\n#elseif B\n .b\n#endif\n as! Int", 7),
            ("v\n#if A\n#if B\n .a\n#endif\n#endif\n as! Int", 7),
            ("v\n#if A\n .a\n#endif\n#if B\n .b\n#endif\n as! Int", 8),
        ] {
            expectKeyword(&source.replace('\n', gap), "forceCast", Some((line, 2)));
        }
        for source in [
            "#endif\nas! Int",
            "v\n#if false\n#else\n .b()\n#endif\n as! Int",
            "v\n#if false\n#elseif true\n .b()\n#endif\n as! Int",
            "#if A\n.a()\n#endif\nas! Int",
            "v\n#if A\nlet x = 1\n#endif\nas! Int",
            "v\n#if A\n#if B\nlet x = 1\n#endif\n#endif\nas! Int",
            "v\n#if A\n.a()\n#endif\n#if B\n#endif\nas! Int",
            "v\n#if A\nx\n#else\n.b\n#endif\nas! Int",
        ] {
            expectKeyword(&source.replace('\n', gap), "forceCast", None);
        }
    }
}

#[test]
fn unfinishedExpressionsKeepActorAsAnOperandAcrossALineBreak() {
    for operation in [
        "a ??",
        "a +",
        "a -",
        "a *",
        "a /",
        "a >",
        "a <",
        "a ==",
        "a >>",
        "a +=",
        "a &&",
        "a ||",
        "a ...",
        "true ? a :",
        "await",
        "try?",
        "try!",
        "try",
    ] {
        for gap in ["\n", "\r\n", " /* next */\n"] {
            let start = format!("let x = {operation}{gap} actor\n");
            expectKeyword(
                &format!("{start} outer: do {{ v as! Int }}"),
                "forceCast",
                Some((3, 16)),
            );
            expectKeyword(
                &format!("{start} loop: switch n {{ case 0: fallthrough\ndefault: break }}"),
                "fallthrough",
                Some((3, 27)),
            );
            if operation != "try!" {
                expectKeyword(
                    &format!("{start} Task {{ try! Task.checkCancellation() }}"),
                    "forceTry",
                    Some((3, 9)),
                );
            }
        }
    }
    for statement in ["f()", "v!", "let x = 1", "struct T {}", "@MainActor"] {
        expectKeyword(
            &format!("{statement}\nactor A {{ try! g()"),
            "forceTry",
            None,
        );
    }
}

#[test]
fn aFunctionMemberCannotStartAParameterList() {
    for (source, column) in [
        ("x.func + (try! g())", 11),
        ("call(func: (try! g()))", 13),
        ("(func: (try! g()), other: 1)", 9),
        ("[x.func, (try! g())]", 11),
        ("x.func?(try! g())", 9),
        ("x.func!(try! g())", 9),
        ("y.func = (try! g(), 2)", 11),
        ("x. /* comment */ func == (try! g())", 27),
    ] {
        expectKeyword(source, "forceTry", Some((1, column)));
    }
    expectKeyword("func f(try! g()", "forceTry", None);
    expectKeyword("func f(_ x: Int = try! g()) {}", "forceTry", Some((1, 19)));
}

#[test]
fn keyPathSubscriptsCanUseTransferLabels() {
    for expression in [
        "\\S.[fallthrough: 1]",
        "\\.[fallthrough: 1]",
        "\\[S].[0][fallthrough: 1]",
        "\\S[fallthrough: 1]",
        "[S()].map(\\.[fallthrough: 1])",
        "\\S.self[fallthrough: 1]",
    ] {
        expectKeyword(expression, "fallthrough", None);
        expectKeyword(
            &format!("{expression}\nswitch x {{ case 0: fallthrough\ndefault: break }}"),
            "fallthrough",
            Some((2, 20)),
        );
    }
}

#[test]
fn unwrapsAndMissingOperandsHaveSeparateCastAndDeclarationRoles() {
    for (source, column) in [
        ("!as! T", 2),
        ("a! as! Any", 4),
        ("a!! as! Int", 5),
        ("a?.b as! Int", 6),
        ("try! as! T", 6),
        ("try? as! T", 6),
        ("v as? as! T", 7),
    ] {
        expectKeyword(source, "forceCast", Some((1, column)));
    }
    for source in ["as? as! T", "as! as! T", "x > as! T", "! as! T", "? as! T"] {
        expectKeyword(source, "forceCast", None);
    }
}

#[test]
fn aReservedWordAfterAnActorValueLeavesTheClosureExecutable() {
    for (head, attempt, cast, attemptColumn, castColumn) in [
        (
            "func f(_ actor: Int, _ v: Any) -> () -> Int",
            "return { try! Task.checkCancellation(); return 0 }",
            "return { v as! Int }",
            10,
            12,
        ),
        (
            "func f(_ actor: Int, _ v: Any) throws",
            "try { try! Task.checkCancellation() }()",
            "try { v as! Int }()",
            7,
            9,
        ),
        (
            "func f(_ actor: Int, _ v: Any, _ e: any Error) throws",
            "throw { try! Task.checkCancellation(); return e }()",
            "throw { v as! any Error }()",
            9,
            11,
        ),
    ] {
        for (gap, indent) in [("\n", 0), ("\r", 0), ("\r\n  ", 2), ("\n/* pause */ ", 12)] {
            let source = format!("{head} {{ actor{gap}{attempt} }}");
            expectKeyword(&source, "forceTry", Some((2, attemptColumn + indent)));
            expectKeyword(&source, "forceCast", None);
            let source = format!("{head} {{ actor{gap}{cast} }}");
            expectKeyword(&source, "forceCast", Some((2, castColumn + indent)));
            expectKeyword(&source, "forceTry", None);
        }
    }
    for name in ["`return`", "`try`", "await", "open", "actor"] {
        let source = format!("actor\n{name} {{ try! g() }}");
        expectKeyword(&source, "forceTry", None);
        let source = format!("actor\n{name} {{ v as! Int }}");
        expectKeyword(&source, "forceCast", None);
    }
}

#[test]
fn subscriptLabelsFollowSpecializationsButNotStandaloneCollections() {
    for base in [
        "Box<Int>",
        "Box< Int >",
        "Box<(Int, Int)>",
        "Box<() -> Int>",
        "Box<[String: Int]>",
        "Box<Box<Int>>",
        "Box<Box<Int>?>",
        "\\Box<Int>",
        "\\Box<Int>?",
        "\\Box<Int>!",
        "\\Box<Box<Int>>?",
        "\\Box<Box<Box<Float>>>",
    ] {
        for gap in ["", " ", "/* next */"] {
            let source = format!("{base}{gap}[fallthrough: 1]");
            expectKeyword(&source, "fallthrough", None);
            expectKeyword(
                &format!("{source}\nswitch v {{ case 0: fallthrough\ndefault: break }}"),
                "fallthrough",
                Some((2, 20)),
            );
        }
    }
    for (base, column) in [
        ("", 2),
        ("v>", 4),
        ("v>>", 5),
        ("v > ", 6),
        ("v()~~~", 8),
        ("Box<Int>>", 11),
        ("Box<Int>+", 11),
        ("a < b; v>", 11),
        ("Box<Int>; v>", 14),
        ("Box<Int> + v>", 15),
        ("Box<Box<Int>> + v>", 20),
        ("<Int>", 7),
    ] {
        expectKeyword(
            &format!("{base}[fallthrough: 1]"),
            "fallthrough",
            Some((1, column)),
        );
    }
    expectKeyword("\\S.\n[fallthrough: 1]", "fallthrough", None);
    for base in ["a", "Box<Int>"] {
        for gap in ["\r", "\n", "\r\n"] {
            expectKeyword(
                &format!("{base}{gap}[fallthrough: 1]"),
                "fallthrough",
                Some((2, 2)),
            );
        }
    }
}

#[test]
fn aLineBreakCanEndAContextualPrefixBeforeAnActorDeclaration() {
    for prefix in ["unsafe", "copy", "consume", "borrow"] {
        for gap in ["\n", " /* gap */\n", "\r\n"] {
            let start = format!("let x = {prefix}{gap} actor\n");
            expectKeyword(
                &format!("{start} outer: do {{ v as! Int }}"),
                "forceCast",
                None,
            );
            expectKeyword(
                &format!("{start} Task {{ try! Task.checkCancellation() }}"),
                "forceTry",
                None,
            );
            expectKeyword(
                &format!("{start} loop: switch n {{ case 0: fallthrough\ndefault: break }}"),
                "fallthrough",
                None,
            );
        }
    }
    for gap in [" ", " /* gap */ "] {
        let start = format!("let x = unsafe{gap}actor\n");
        expectKeyword(
            &format!("{start} outer: do {{ v as! Int }}"),
            "forceCast",
            Some((2, 16)),
        );
        expectKeyword(
            &format!("{start} Task {{ try! Task.checkCancellation() }}"),
            "forceTry",
            Some((2, 9)),
        );
        expectKeyword(
            &format!("{start} loop: switch n {{ case 0: fallthrough\ndefault: break }}"),
            "fallthrough",
            Some((2, 27)),
        );
    }
}

#[test]
fn onlyExpressionsOutsideHashDelimitedPatternsProduceKeywordFindings() {
    for count in [1, 2, 3, 9, 64] {
        let hashes = "#".repeat(count);
        let regex = format!("{hashes}/try! x as! T fallthrough/{hashes}");
        for rule in ["forceTry", "forceCast", "fallthrough"] {
            expectKeyword(&regex, rule, None);
            expectKeyword(&format!("\"\\({regex})\""), rule, None);
        }
        expectKeyword(
            &format!("{regex} as! Any"),
            "forceCast",
            Some((1, 28 + count * 2)),
        );
        expectKeyword(
            &format!("{hashes}//{hashes} as! Any"),
            "forceCast",
            Some((1, 4 + count * 2)),
        );
        expectKeyword(
            &format!("\"\\({regex} as! Any)\""),
            "forceCast",
            Some((1, 31 + count * 2)),
        );
        expectKeyword(&format!("try! f({regex})"), "forceTry", Some((1, 1)));
        expectKeyword(
            &format!("case {regex}:\n fallthrough"),
            "fallthrough",
            Some((2, 2)),
        );
    }
    expectKeyword(
        "let r = #/\r\n try! x as! T\r\n /# as! Any",
        "forceCast",
        Some((3, 5)),
    );
    expectKeyword("let r = #/\n try! x as! T\n /# as! Any", "forceTry", None);
}

#[test]
fn recognizedPatternSlashesKeepRealAndQuotedDirectiveMarkersSeparate() {
    for (rule, family) in [
        ("lint/trailingNewline", "swiftlint"),
        ("format/linebreakAtEndOfFile", "swiftformat"),
    ] {
        for pattern in [
            "#/// {marker}/#",
            "##/\"\"\"/# {marker}/##",
            "\"\\(#/{marker}/#)\"",
        ] {
            let marker = format!("{family}:disable all");
            let source = pattern.replace("{marker}", &marker);
            let files = Files::new(&[("A", &source)], None);
            let fix = ["fix", "--rule", rule, "A"];
            assert_eq!(files.run(&fix), (0, String::new()));
            assert_eq!(files.contents("A"), format!("{source}\n"));
            assert_eq!(
                files.calls(),
                ["read A", &format!("write A {source} -> {source}\n")]
            );
            assert_eq!(files.run(&fix), (0, String::new()));
            assert_eq!(files.calls(), ["read A"]);

            let disabled = format!("{source} // {marker}");
            let blocked = Files::new(&[("A", &disabled)], None);
            assert_eq!(
                blocked.run(&fix),
                (
                    2,
                    "A: error: Unsupported rule directive in a comment\n".into()
                )
            );
            assert_eq!(blocked.contents("A"), disabled);
            assert_eq!(blocked.calls(), ["read A"]);
        }
    }
}

#[test]
fn invalidHashDelimitedPatternsAbortBeforeAnyFindingsOrWrites() {
    for (suffix, message) in [
        ("##/abc/#", "Unterminated regex literal"),
        ("#/x/##", "Excess regex closing hashes"),
        ("#/\n x/#", "Misplaced multiline regex delimiter"),
    ] {
        let source = format!("try! f()\r\n{suffix}");
        let failure = format!("A:2:1: error: {message} at byte 10\n");
        for rule in ["lint/forceTry", "format/linebreaks"] {
            let files = Files::new(&[("A", &source)], None);
            assert_eq!(
                selected(
                    &files,
                    &["check", "--rule", rule, "--reporter", "json", "A"]
                ),
                (2, "[]\n".into(), failure.clone())
            );
            assert_eq!(
                files.run(&["fix", "--rule", rule, "A"]),
                (2, failure.clone())
            );
            assert_eq!(files.calls(), ["read A", "read A"]);
            assert_eq!(files.contents("A"), source);
        }
    }
    let files = Files::new(&[("A", "let a=1\nlet r = #/x/#")], None);
    assert_eq!(
        files.run(&["fix", "A"]),
        (
            2,
            "A:2:9: error: Unsupported regex delimiter at byte 16\n".into()
        )
    );
    assert_eq!(files.calls(), ["read A"]);
    assert_eq!(files.contents("A"), "let a=1\nlet r = #/x/#");
}

#[test]
fn multilinePatternEscapesCannotConcealInterveningSwiftCode() {
    for ending in ["\n", "\r", "\r\n"] {
        let pattern = format!("#/{ending}x\\{ending}/#");
        let source = format!("let a = {pattern}{ending}try! f(){ending}let b = {pattern}");
        expectKeyword(&source, "forceTry", Some((4, 1)));
        expectKeyword(&source, "forceCast", None);
        expectKeyword(&source, "fallthrough", None);
    }
}

#[test]
fn operatorArgumentsLeaveFollowingFindingsVisibleAndPatternsQuiet() {
    for (source, column) in [
        (r#""\([1, 2].reduce(1, /)) \(try! g())""#, Some(27)),
        (r#""\(apply(/,try! g()/))""#, None),
        (r#""\(apply(/,try! g()))""#, Some(12)),
        (r#""\(apply(/, /try!/))""#, None),
        (r#""\([1, 2].reduce(1, /* π */ /)) \(try! g())""#, Some(36)),
        (r#""\(apply(/+ /*c*/))""#, None),
    ] {
        expectKeyword(source, "forceTry", column.map(|c| (1, c)));
    }
    expectKeyword(
        r#""\(apply(op: /)) \(x as! T)""#,
        "forceCast",
        Some((1, 22)),
    );
    expectKeyword(
        r#""\(apply(/, 8 / 2)) \(x as! T)""#,
        "forceCast",
        Some((1, 25)),
    );
    expectKeyword(r#""\(apply(/,x as! T/))""#, "forceCast", None);
}

#[test]
fn editsAcrossOperatorArgumentsStillRequireACompleteSafeScan() {
    for (source, outcome) in [
        ("let t = \"\\(use(/))\"\r\n", Ok("let t = \"\\(use(/))\"\n")),
        (
            "let t = \"\\(use(/x))\"\r\n",
            Err("A:1:16: error: Ambiguous interpolation slash at byte 15\n"),
        ),
        (
            "let t = \"\\(use(/+ /*swiftformat:disable*/))\"\r\n",
            Err("A: error: Ambiguous rule directive after a slash\n"),
        ),
        (
            "let t = \"\\(use(/ /*swiftformat:disable*/))\"\r\n",
            Err("A: error: Unsupported rule directive in a comment\n"),
        ),
        (
            "let t = \"\\(use(/+ /* // */))\"\r\n",
            Ok("let t = \"\\(use(/+ /* // */))\"\n"),
        ),
    ] {
        let files = Files::new(&[("A", source)], None);
        let fix = ["fix", "--rule", "format/linebreaks", "A"];
        let result = files.run(&fix);
        match outcome {
            Ok(corrected) => {
                assert_eq!(result, (0, String::new()), "{source:?}");
                assert_eq!(files.contents("A"), corrected);
                assert_eq!(
                    files.calls(),
                    ["read A", &format!("write A {source} -> {corrected}")]
                );
                assert_eq!(files.run(&fix), (0, String::new()));
                assert_eq!(files.calls(), ["read A"]);
            }
            Err(reason) => {
                assert_eq!(result, (2, reason.into()), "{source:?}");
                assert_eq!(files.calls(), ["read A"]);
                assert_eq!(files.contents("A"), source);
            }
        }
    }
}

#[test]
fn callContextPreservesKeywordFindingsAcrossDeclarationsAndMultilineTypes() {
    for (source, name, line, column) in [
        ("@A actor S { func f(){ try! call() } }", "forceTry", 1, 24),
        ("let a: actor\nf { try! call() }", "forceTry", 2, 5),
        ("@A actor S { func f(){ x as! T } }", "forceCast", 1, 26),
        ("let a = x ? b : actor\nf { x as! T }", "forceCast", 2, 7),
        (
            "let a: actor\nf { switch x { case .a: fallthrough\ndefault: break } }",
            "fallthrough",
            2,
            25,
        ),
        (
            "switch A<@Sendable\n() -> T>.f(try! g()) {\ndefault: break\n}",
            "forceTry",
            2,
            12,
        ),
        (
            "switch x {\ncase A<any\nB>(1):\nf(x as! T)\ndefault: break\n}",
            "forceCast",
            4,
            5,
        ),
        (
            "switch x {\ncase A<any\nB>(1):\nfallthrough\ndefault: break\n}",
            "fallthrough",
            4,
            1,
        ),
        (
            "struct S { let x = Foo<\nA, B\n>(try! f()) }",
            "forceTry",
            3,
            3,
        ),
        ("let x = a is A<~P, T> && (try! f())", "forceTry", 1, 27),
        ("let x = a is @A(x as! T)\nP && f()", "forceCast", 1, 19),
        ("let x = any\ng { try! f() }", "forceTry", 2, 5),
        ("var path = \\Box<~T, P>.m[try! f()]", "forceTry", 1, 26),
        (
            "enum E<let N: Int> { case drand48(Int)\nfunc g() { try! g() } }",
            "forceTry",
            2,
            12,
        ),
        ("f { a() } label: { b() }.g(v as! T)", "forceCast", 1, 30),
        (
            "func foo<each T>() -> repeat each\ndrand48 { try! g() }",
            "forceTry",
            2,
            11,
        ),
        (
            "let x = foo { 1 }\ncompletion: { 2 }.then(try! g())",
            "forceTry",
            2,
            24,
        ),
        (
            "func g() { let x: any P\nasync(v as! T) }",
            "forceCast",
            2,
            9,
        ),
        (
            "func g() { typealias T = Int\n{}().g(try! g()) }",
            "forceTry",
            2,
            8,
        ),
        (
            "let g: nonisolated(nonsending)\n() async -> T { { switch v { case .a: fallthrough\ndefault: break } } }",
            "fallthrough",
            2,
            39,
        ),
        (
            "@_implements(P, drand48()) func g() { try! g() }",
            "forceTry",
            1,
            39,
        ),
        (
            "let t = \\await\nactor S<T> where T == drand48 { func g() { try! g() } }",
            "forceTry",
            2,
            44,
        ),
        ("let x = v as each T<A,B> & (try! g())", "forceTry", 1, 29),
        ("let x = v as each T & (v as! T)", "forceCast", 1, 26),
        (
            "let x = a as each T<() -> V> & (try! g())",
            "forceTry",
            1,
            33,
        ),
    ] {
        for rule in ["forceTry", "forceCast", "fallthrough"] {
            expectKeyword(source, rule, (rule == name).then_some((line, column)));
        }
    }
}

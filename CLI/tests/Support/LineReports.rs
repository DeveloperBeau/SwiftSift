//! Lint JSON and editor lines use different coordinates on the same source.
use super::{Files, selected};

#[test]
fn trailingNewlineJSONUsesTheLastScalarAndXcodeUsesThePhysicalBreak() {
    for (prefix, jsonBreaks, physicalBreaks) in [
        ("let π = 1", 0, 0),
        ("\u{feff}let π = 1\r\nlet x = 2", 2, 1),
        ("// x\r// y\nlet z = 3", 2, 2),
        ("// 💡\r\n// x\r\nπ", 4, 2),
        ("let r = #/\r\n x\r\n /#", 4, 2),
    ] {
        for (tail, jsonBase, physicalBase) in [
            ("", 1, 1),
            ("\n\n", 2, 2),
            ("\n\r\n", 3, 2),
            ("\r\n\n", 3, 2),
            ("\r\n\r\n", 4, 2),
            ("\r\r\n", 3, 2),
            ("\n\r", 2, 2),
            ("\r\r", 2, 2),
            ("\r\n\r", 3, 2),
            ("\r\n\n\r\n", 5, 3),
        ] {
            let source = format!("{prefix}{tail}");
            let jsonLine = jsonBreaks + jsonBase;
            let editorLine = physicalBreaks + physicalBase;
            let files = Files::new(
                &[("A", &source), ("B", "let b = 0\n"), ("C", "let c = 2")],
                None,
            );
            let row = |name: &str, line: usize| {
                format!(
                    r#"{{"file":"{name}","line":{line},"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}}"#
                )
            };
            let json = [
                "check",
                "--rule",
                "lint/trailingNewline",
                "--reporter",
                "json",
                "A",
                "B",
                "C",
            ];
            assert_eq!(
                selected(&files, &json),
                (
                    0,
                    format!("[{},{}]\n", row("A", jsonLine), row("C", 1)),
                    String::new()
                ),
                "{source:?}"
            );
            let editor = ["check", "--rule", "lint/trailingNewline", "A"];
            assert_eq!(
                selected(&files, &editor),
                (
                    0,
                    format!(
                        "A:{editorLine}:1: warning: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n"
                    ),
                    String::new()
                ),
                "{source:?}"
            );
            assert_eq!(files.contents("A"), source);
            assert_eq!(files.calls(), ["read A", "read B", "read C", "read A"]);
        }
    }
}

#[test]
fn onlyATrailingLintFindingCanMoveInsideAFinalCRLF() {
    for count in [1, 2, 3, 7, 32, 65, 128, 257] {
        let source = format!("{}\u{3c0}\r\n\r\n", "\r\n".repeat(count));
        let files = Files::new(&[("A", &source)], None);
        let report = |name: &str| {
            selected(
                &files,
                &["check", "--rule", name, "--reporter", "json", "A"],
            )
        };
        let head = concat!(
            r#"[{"file":"A","line":1,"reason":"Files should not contain leading whitespace","rule_id":"leading_whitespace","character":null,"severity":"Warning","type":"Leading Whitespace"}]"#,
            "\n"
        );
        assert_eq!(
            report("lint/leadingWhitespace"),
            (0, head.into(), String::new())
        );
        let tail = format!(
            r#"[{{"file":"A","line":{},"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}}]"#,
            2 * count + 4
        );
        assert_eq!(
            report("lint/trailingNewline"),
            (0, format!("{tail}\n"), String::new())
        );
        let rows: Vec<_> = (1..=count+2).map(|line|format!(r#"{{"file":"A","line":{line},"reason":"Use specified linebreak character for all linebreaks (CR, LF or CRLF).","rule_id":"linebreaks"}}"#)).collect();
        assert_eq!(
            report("format/linebreaks"),
            (
                1,
                format!("[{}]\n", rows.join(",")),
                "Source input did not pass lint check.\n".into()
            )
        );
        assert_eq!(files.calls(), ["read A", "read A", "read A"]);
        assert_eq!(files.contents("A"), source);
        let fix = ["fix", "--rule", "lint/trailingNewline", "A"];
        let corrected = format!("{}π\r\n", "\r\n".repeat(count));
        assert_eq!(files.run(&fix), (0, String::new()));
        assert_eq!(
            files.calls(),
            ["read A", &format!("write A {source} -> {corrected}")]
        );
        assert_eq!(files.contents("A"), corrected);
        assert_eq!(files.run(&fix), (0, String::new()));
        assert_eq!(files.calls(), ["read A"]);
        assert_eq!(
            report("lint/trailingNewline"),
            (0, "[]\n".into(), String::new())
        );
    }
}

#[test]
fn mixedLineRunsDoNotLeakAcrossFilesOrARejectedSource() {
    for seed in 0..243 {
        let mut sequence = seed;
        let mut source = String::new();
        // Five single breaks and the repeated CRLF suffix give line nine.
        let mut line = 9;
        for _ in 0..5 {
            let (ending, extra) = [("\n", 0), ("\r", 0), ("\r\n", 1)][sequence % 3];
            sequence /= 3;
            line += extra;
            source.push_str("// 🐝");
            source.push_str(ending);
        }
        source.push_str("let v = 1\r\n\r\n");
        let broken = "// hi\r\n\"";
        let files = Files::new(
            &[("A", &source), ("B", broken), ("C", "π\r\n"), ("D", "π")],
            None,
        );
        let json = [
            "check",
            "--reporter",
            "json",
            "--rule",
            "lint/trailingNewline",
            "A",
            "B",
            "C",
            "D",
        ];
        let expected = format!(
            concat!(
                r#"[{{"file":"A","line":{},"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}},"#,
                r#"{{"file":"D","line":1,"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}}]"#,
                "\n"
            ),
            line
        );
        assert_eq!(
            selected(&files, &json),
            (
                2,
                expected,
                "B:2:1: error: Unterminated string at byte 7\n".into()
            ),
            "{seed}"
        );
        assert_eq!(files.calls(), ["read A", "read B", "read C", "read D"]);
        assert_eq!(files.contents("A"), source);
        assert_eq!(files.contents("B"), broken);
        assert_eq!(files.contents("C"), "π\r\n");
        assert_eq!(files.contents("D"), "π");
    }
}

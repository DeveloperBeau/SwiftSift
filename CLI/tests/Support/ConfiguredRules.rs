use super::{Closed, Files, OsString, selected};

#[test]
fn oneExplicitLintRuleUsesTheProfileEvenIfTheListAndPathsExcludeIt() {
    let profile = r#"schema = 1
[lint]
rules = []
included = ["Other"]
excluded = ["A"]
[lint.settings]
forceCast = "warning"
forceTry = { severity = "WaRning", extra = true }
fallthrough = "ERROR"
leadingWhitespace = { severity = "error" }
trailingNewline = "error"
"#;
    for (name, source, control, status, xcode, json, after) in [
        (
            "forceCast",
            "x as! Int\n",
            "x as? Int\n",
            0,
            "A:1:3: warning: Force Cast Violation: Force casts should be avoided (force_cast)\n",
            r#"[{"file":"A","line":1,"reason":"Force casts should be avoided","rule_id":"force_cast","character":3,"severity":"Warning","type":"Force Cast"}]"#,
            "x as! Int\n",
        ),
        (
            "forceTry",
            "π\r\ntry! g()\n",
            "try? g()\n",
            0,
            "A:2:1: warning: Force Try Violation: Force tries should be avoided (force_try)\n",
            r#"[{"file":"A","line":3,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Warning","type":"Force Try"}]"#,
            "π\r\ntry! g()\n",
        ),
        (
            "fallthrough",
            "switch n { case 1: fallthrough\ndefault: break }\n",
            "x.fallthrough()\n",
            2,
            "A:1:20: error: Fallthrough Violation: Fallthrough should be avoided (fallthrough)\n",
            r#"[{"file":"A","line":1,"reason":"Fallthrough should be avoided","rule_id":"fallthrough","character":20,"severity":"Error","type":"Fallthrough"}]"#,
            "switch n { case 1: fallthrough\ndefault: break }\n",
        ),
        (
            "leadingWhitespace",
            "  let x = 1\n",
            "let x = 1\n",
            2,
            "A:1:1: error: Leading Whitespace Violation: Files should not contain leading whitespace (leading_whitespace)\n",
            r#"[{"file":"A","line":1,"reason":"Files should not contain leading whitespace","rule_id":"leading_whitespace","character":null,"severity":"Error","type":"Leading Whitespace"}]"#,
            "let x = 1\n",
        ),
        (
            "trailingNewline",
            "let x = 1",
            "let x = 1\n",
            2,
            "A:1:1: error: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n",
            r#"[{"file":"A","line":1,"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Error","type":"Trailing Newline"}]"#,
            "let x = 1\n",
        ),
    ] {
        let rule = format!("lint/{name}");
        let path = "team π.toml";
        for (input, expected, text, array, result) in [
            (source, status, xcode, json, after),
            (control, 0, "", "[]", control),
            (source, status, xcode, json, after),
        ] {
            let files = Files::new(&[(path, profile), ("A", input)], None);
            let command = ["check", "--config", path, "--rule", &rule, "A", "A"];
            assert_eq!(
                selected(&files, &command),
                (expected, text.into(), String::new()),
                "{name}"
            );
            let command = [
                "check",
                "--reporter",
                "json",
                "--rule",
                &rule,
                "--config",
                path,
                "--",
                "A",
            ];
            assert_eq!(
                selected(&files, &command),
                (expected, format!("{array}\n"), String::new()),
                "{name}"
            );
            assert_eq!(
                files.calls(),
                ["read team π.toml", "read A", "read team π.toml", "read A"]
            );
            assert_eq!(files.contents("A"), input);
            for iteration in 0..2 {
                let command = ["fix", "--rule", &rule, "--config", path, "--", "A", "A"];
                assert_eq!(
                    selected(&files, &command),
                    (0, String::new(), String::new())
                );
                let mut calls = vec!["read team π.toml".to_owned(), "read A".to_owned()];
                if iteration == 0 && input != result {
                    calls.push(format!("write A {input} -> {result}"));
                }
                assert_eq!(files.calls(), calls);
                assert_eq!(files.contents("A"), result);
                assert_eq!(files.contents(path), profile);
            }
        }
    }
}

#[test]
fn selectingOneConfiguredRuleDoesNotChangeOtherRuns() {
    let settings =
        "schema=1\n[lint.settings]\nforceTry='warning'\nforceCast='error'\nfallthrough='error'";
    let files = Files::new(
        &[
            ("style", settings),
            ("other", "schema=1"),
            ("A", "try! f()"),
            ("B", "try! g()"),
            ("C", "try? ok()"),
        ],
        None,
    );
    for level in ["warning", "error", "warning"] {
        let file = if level == "warning" { "style" } else { "other" };
        let code = if level == "warning" { 0 } else { 2 };
        let args = [
            "check",
            "--rule",
            "lint/forceTry",
            "--config",
            file,
            "--reporter",
            "xcode",
            "B",
            "A",
            "B",
            "C",
        ];
        let expected = format!(
            "B:1:1: {level}: Force Try Violation: Force tries should be avoided (force_try)\nA:1:1: {level}: Force Try Violation: Force tries should be avoided (force_try)\n"
        );
        assert_eq!(selected(&files, &args), (code, expected, String::new()));
        assert_eq!(
            files.calls(),
            [
                format!("read {file}"),
                "read B".to_owned(),
                "read A".to_owned(),
                "read C".to_owned()
            ]
        );
        let args = ["check", "--rule", "lint/forceTry", "A"];
        assert_eq!(
            selected(&files, &args),
            (
                2,
                "A:1:1: error: Force Try Violation: Force tries should be avoided (force_try)\n"
                    .into(),
                String::new()
            )
        );
        assert_eq!(files.calls(), ["read A"]);
    }
}

#[test]
fn invalidSeveritiesWarnOncePerRuleAndDefaultIndependently() {
    let input = "schema=1\n[lint.settings]\nforceTry='ignore'\nforceCast={}\nfallthrough={severity=1}\nleadingWhitespace=true\ntrailingNewline=[]";
    let warning = concat!(
        "warning: Invalid configuration for 'force_cast' rule. Falling back to default.\n",
        "warning: Invalid configuration for 'force_try' rule. Falling back to default.\n",
        "warning: Invalid configuration for 'fallthrough' rule. Falling back to default.\n",
        "warning: Invalid configuration for 'leading_whitespace' rule. Falling back to default.\n",
        "warning: Invalid configuration for 'trailing_newline' rule. Falling back to default.\n",
    );
    let files = Files::new(
        &[
            ("style", input),
            ("A", "try! f()\n"),
            ("B", "try? f()\n"),
            ("C", "fallthrough\n"),
        ],
        None,
    );
    for (args, code, out) in [
        (
            vec![
                "check",
                "--rule",
                "lint/forceTry",
                "--config",
                "style",
                "A",
                "B",
            ],
            2,
            "A:1:1: error: Force Try Violation: Force tries should be avoided (force_try)\n",
        ),
        (
            vec![
                "fix",
                "--config",
                "style",
                "--rule",
                "lint/forceTry",
                "A",
                "B",
            ],
            0,
            "",
        ),
        (
            vec![
                "check",
                "--config",
                "style",
                "--rule",
                "lint/fallthrough",
                "C",
                "B",
            ],
            0,
            "C:1:1: warning: Fallthrough Violation: Fallthrough should be avoided (fallthrough)\n",
        ),
        (
            vec![
                "check",
                "--config",
                "style",
                "--rule",
                "lint/fallthrough",
                "A",
                "B",
            ],
            0,
            "",
        ),
    ] {
        assert_eq!(selected(&files, &args), (code, out.into(), warning.into()));
        assert_eq!(
            files.calls(),
            ["read style", &format!("read {}", args[5]), "read B"]
        );
        assert_eq!(files.contents("style"), input);
    }
}

#[test]
fn configurationErrorsDoNotStartAReportOrTouchSources() {
    for (profile, reason) in [
        (None, "Missing"),
        (Some("schema=2"), "Expected schema = 1."),
        (
            Some("schema=1\n[lint.settings]\ntrailingComma='WARNING'"),
            "Invalid trailingComma settings.",
        ),
        (
            Some("schema=1\n[lint.settings]\nopeningBrace={ignoreMultilineTypeHeaders=1}"),
            "Invalid openingBrace setting ignoreMultilineTypeHeaders.",
        ),
        (
            Some("schema=1\n[format.settings]\ntrailingCommas='invalid'"),
            "Invalid format setting trailingCommas.",
        ),
        (
            Some("schema=1\n[format.settings]\nallman=1"),
            "Invalid format setting allman.",
        ),
        (
            Some("schema=1\n[lint]\nrules=['bad']"),
            "Unknown lint rule bad.",
        ),
        (
            Some("schema=1\n[lint.settings]\nforceTry=1\nforceTry=2"),
            "Repeated key at line 4.",
        ),
    ] {
        for command in ["check", "fix"] {
            let mut contents = vec![("a", "value")];
            if let Some(value) = profile {
                contents.push(("profile", value));
            }
            let files = Files::new(&contents, None);
            let mut args = vec![
                command,
                "--rule",
                "lint/trailingNewline",
                "--config",
                "profile",
            ];
            if command == "check" {
                args.extend(["--reporter", "json"]);
            }
            args.push("a");
            assert_eq!(
                selected(&files, &args),
                (2, String::new(), format!("profile: error: {reason}\n"))
            );
            assert_eq!(files.calls(), ["read profile"]);
            assert_eq!(files.contents("a"), "value");
        }
    }
}

#[test]
fn aLostConfigurationWarningStopsBeforeTheFirstFile() {
    let settings = "schema=1\n[lint.settings]\ntrailingNewline='warn'";
    for mode in ["check", "fix"] {
        for mut stream in [Closed::duringWrite, Closed::duringFlush] {
            let files = Files::new(&[("style", settings), ("A", "x")], None);
            let mut output = vec![];
            let args = [
                mode,
                "--config",
                "style",
                "--rule",
                "lint/trailingNewline",
                "A",
            ]
            .map(OsString::from);
            assert_eq!(CLI::run(args, &files, &files, &mut output, &mut stream), 2);
            assert!(output.is_empty());
            assert_eq!(files.calls(), ["read style"]);
            assert_eq!(files.contents("A"), "x");
        }
    }
}

#[test]
fn profileOptionMisuseFailsBeforeReadingAnyFile() {
    let files = Files::new(&[("style", "schema=1"), ("A", "x")], None);
    for mode in ["check", "fix"] {
        for suffix in [
            vec!["--config", "style", "A"],
            vec!["--rule", "format/linebreaks", "--config", "style", "A"],
            vec!["--rule", "lint/trailingNewline", "--config"],
            vec!["--rule", "lint/trailingNewline", "--config", "--", "A"],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "-profile",
                "A",
            ],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "style",
                "--config",
                "A",
                "style",
            ],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "style",
                "--config",
                "A",
                "other",
            ],
            vec!["--rule", "lint/trailingNewline", "--config", "", "A"],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "bad\nname",
                "A",
            ],
            vec!["--rule", "lint/trailingNewline", "A", "--config", "style"],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "style",
                "A",
                "style",
            ],
            vec![
                "--rule",
                "lint/trailingNewline",
                "--config",
                "style",
                "A",
                "./style",
            ],
            vec!["--rule", "lint/trailingNewline", "--config", "style"],
        ] {
            let mut args = vec![mode];
            args.extend(suffix);
            let (status, out, err) = selected(&files, &args);
            assert_eq!((status, out), (2, String::new()), "{args:?}");
            assert!(err.starts_with("sift: error: "), "{err:?}");
            assert!(err.contains("\nUsage: sift "), "{err:?}");
            assert!(files.calls().is_empty(), "{args:?}");
        }
    }
}

#[test]
fn invalidSettingsStillAllowOnlyTheVerifiedReplacement() {
    let warning =
        "warning: Invalid configuration for 'trailing_newline' rule. Falling back to default.\n";
    let input = "schema=1\n[lint.settings]\ntrailingNewline='disabled'";
    for failed in [None, Some("A"), None] {
        let files = Files::new(&[("profile", input), ("A", "x"), ("B", "y\n")], failed);
        let args = [
            "fix",
            "--config",
            "profile",
            "--rule",
            "lint/trailingNewline",
            "A",
            "B",
        ];
        let expected = if failed.is_some() {
            (
                2,
                String::new(),
                format!("{warning}A: error: Changed on disk\n"),
            )
        } else {
            (0, String::new(), warning.into())
        };
        assert_eq!(selected(&files, &args), expected);
        assert_eq!(
            files.calls(),
            ["read profile", "read A", "write A x -> x\n", "read B"]
        );
        assert_eq!(
            files.contents("A"),
            if failed.is_some() { "x" } else { "x\n" }
        );
        assert_eq!(files.contents("B"), "y\n");
        assert_eq!(files.contents("profile"), input);
    }
}

#[test]
fn configuredLevelsAreIndependentAcrossGeneratedBatches() {
    let filesFor = |key: &str, level: &str| {
        format!("schema=1\n[lint.settings]\n{key}={{severity='{level}'}}\n")
    };
    for index in 0..64 {
        let mut spelling = "forceTry".to_owned();
        spelling.insert(index % 9, 'x');
        for (key, level, expected) in [
            ("forceTry", "WARNING", 0),
            (spelling.as_str(), "warning", 2),
            ("forceTry", "error", 2),
            ("fallthrough", "warning", 2),
            ("forceTry", "warning", 0),
        ] {
            let document = filesFor(key, level);
            let source = format!("{}try! f()\n", " ".repeat(index));
            let files = Files::new(&[("cfg", &document), ("A", &source)], None);
            let mut parameters = [
                "--rule",
                "lint/forceTry",
                "--config",
                "cfg",
                "--reporter",
                "xcode",
            ];
            parameters.rotate_left(index % 3 * 2);
            let mut args = vec!["check"];
            args.extend(parameters);
            args.extend(["--", "A"]);
            let level = if expected == 2 { "error" } else { "warning" };
            let output = format!(
                "A:1:{}: {level}: Force Try Violation: Force tries should be avoided (force_try)\n",
                index + 1
            );
            assert_eq!(selected(&files, &args), (expected, output, String::new()));
            assert_eq!(files.calls(), ["read cfg", "read A"]);
            assert_eq!(files.contents("cfg"), document);
            assert_eq!(files.contents("A"), source);
        }
    }
}

#[test]
fn currentDirectoryComponentsAreIgnoredButParentsCanTraverseLinks() {
    for mode in ["fix", "check"] {
        for (key, input) in [
            ("./style", "style"),
            ("./-flags", "-flags"),
            ("folder/style", "folder//./style"),
            ("a/./profile", "a//profile"),
            ("././x/./style", "x/style"),
        ] {
            let files = Files::new(&[(key, "schema=1"), (input, "x")], None);
            let (status, out, err) = selected(
                &files,
                &[
                    mode,
                    "--config",
                    key,
                    "--rule",
                    "lint/trailingNewline",
                    "--",
                    "A",
                    input,
                ],
            );
            assert_eq!((status, out), (2, String::new()));
            assert!(err.starts_with(
                "sift: error: The configuration cannot be a source file.\nUsage: sift "
            ));
            assert!(files.calls().is_empty());
        }
        for (key, input) in [("style", "link/../style"), ("link/../style", "style")] {
            let files = Files::new(&[(key, "schema=1"), (input, "x\n")], None);
            let (status, out, err) = selected(
                &files,
                &[
                    mode,
                    "--config",
                    key,
                    "--rule",
                    "lint/trailingNewline",
                    "--",
                    input,
                ],
            );
            assert_eq!((status, out, err), (0, String::new(), String::new()));
            assert_eq!(
                files.calls(),
                [format!("read {key}"), format!("read {input}")]
            );
        }
    }
}

#[test]
fn everySourceAccessExcludesTheProfileEvenAfterAnAliasFailure() {
    let profile = "schema=1\n[lint.settings]\ntrailingNewline='warning'";
    let mut files = Files::new(
        &[
            ("config", profile),
            ("link", "first"),
            ("--config", "good"),
            ("late", "second"),
            ("end", "last"),
        ],
        None,
    );
    files.readAlias = Some("link");
    files.writeAlias = Some("late");
    let mut args = [
        "fix",
        "--rule",
        "lint/trailingNewline",
        "--config",
        "config",
        "--",
        "link",
        "--config",
        "late",
        "end",
        "link",
        "end",
    ];
    assert_eq!(
        selected(&files, &args),
        (
            2,
            String::new(),
            "link: error: Alias on read\nlate: error: Alias on write\n".into()
        )
    );
    assert_eq!(
        files.guards.take(),
        [
            "read link excluding config",
            "read --config excluding config",
            "write --config excluding config",
            "read late excluding config",
            "write late excluding config",
            "read end excluding config",
            "write end excluding config",
        ]
    );
    assert_eq!(
        files.calls(),
        [
            "read config",
            "read --config",
            "write --config good -> good\n",
            "read late",
            "read end",
            "write end last -> last\n"
        ]
    );
    assert_eq!(files.contents("link"), "first");
    assert_eq!(files.contents("late"), "second");
    assert_eq!(files.contents("--config"), "good\n");
    assert_eq!(files.contents("end"), "last\n");
    args[0] = "check";
    assert_eq!(selected(&files, &args), (
        2, "late:1:1: warning: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n".into(),
        "link: error: Alias on read\n".into()
    ));
    assert_eq!(
        files.guards.take(),
        [
            "read link excluding config",
            "read --config excluding config",
            "read late excluding config",
            "read end excluding config"
        ]
    );
    assert_eq!(
        files.calls(),
        ["read config", "read --config", "read late", "read end"]
    );
    assert_eq!(files.contents("config"), profile);
    assert_eq!(
        selected(
            &files,
            &["check", "--rule", "lint/forceTry", "--", "--config", "link"]
        ),
        (0, String::new(), String::new())
    );
    assert_eq!(files.calls(), ["read --config", "read link"]);
    assert!(files.guards.take().is_empty());
}

#[test]
fn invalidNeighborsDoNotChangeTheSelectedSeverityOrPolluteJSON() {
    let profile =
        "schema=1\n[lint.settings]\nforceCast=1\nforceTry='warning'\nfallthrough='ignore'";
    let files = Files::new(
        &[("cfg", profile), ("A", "try! f()\n"), ("B", "try? g()\n")],
        None,
    );
    let warnings = concat!(
        "warning: Invalid configuration for 'force_cast' rule. Falling back to default.\n",
        "warning: Invalid configuration for 'fallthrough' rule. Falling back to default.\n"
    );
    let json = concat!(
        r#"[{"file":"A","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Warning","type":"Force Try"}]"#,
        "\n"
    );
    for (command, out) in [("check", json), ("fix", ""), ("check", json)] {
        let mut args = vec![command, "--config", "cfg", "--rule", "lint/forceTry"];
        if command == "check" {
            args.extend(["--reporter", "json"]);
        }
        args.extend(["A", "B"]);
        assert_eq!(selected(&files, &args), (0, out.into(), warnings.into()));
        assert_eq!(files.calls(), ["read cfg", "read A", "read B"]);
        assert_eq!(
            files.guards.take(),
            ["read A excluding cfg", "read B excluding cfg"]
        );
        assert_eq!(files.contents("A"), "try! f()\n");
        assert_eq!(files.contents("cfg"), profile);
    }
}

#[test]
fn onlyExecutableLintLevelsWarnAndRuleListingStaysIndependent() {
    let template = r#"schema=1
[lint]
rules=["forceTry","forceCast","indentationWidth"]
analyze=["unusedImport"]
[lint.settings]
forceCast="warning"
indentationWidth={indentationWidth=2}
lineLength={warning=120}
todo="bogus"
unknownRule=1
force_try="bad"
unusedImport=1
linebreaks="bad"
openingBrace={ignoreMultilineTypeHeaders=true}
trailingComma="error"
[format]
rules=["linebreaks"]
[format.settings]
forceCast="error"
forceTry=2
trailingCommas="always"
allman=true
[patterns.sample]
forceCast="error"
forceTry=false
"#;
    let listing = "lint/forceCast\nlint/forceTry\nlint/indentationWidth\nanalyze/unusedImport\nformat/linebreaks\n";
    let warning = "warning: Invalid configuration for 'force_try' rule. Falling back to default.\n";
    let finding =
        "A:1:3: warning: Force Cast Violation: Force casts should be avoided (force_cast)\n";
    for (entry, diagnostics) in [
        ("", ""),
        ("forceTry='ignore'", warning),
        ("forceTry='error'", ""),
        ("forceTry={}", warning),
        ("", ""),
    ] {
        let document = template.replace("[lint.settings]", &format!("[lint.settings]\n{entry}"));
        let files = Files::new(&[("team", &document), ("A", "v as! T\n")], None);
        for mode in ["rules", "check", "fix", "rules"] {
            let mut args = vec![mode, "--config", "team"];
            let (out, err) = if mode == "rules" {
                (listing, "")
            } else {
                args.extend(["--rule", "lint/forceCast", "A"]);
                (if mode == "check" { finding } else { "" }, diagnostics)
            };
            assert_eq!(
                selected(&files, &args),
                (0, out.into(), err.into()),
                "{mode} {entry}"
            );
            if mode == "rules" {
                assert_eq!(files.calls(), ["read team"]);
                assert!(files.guards.take().is_empty());
            } else {
                assert_eq!(files.calls(), ["read team", "read A"]);
                assert_eq!(files.guards.take(), ["read A excluding team"]);
            }
            assert_eq!(files.contents("team"), document);
            assert_eq!(files.contents("A"), "v as! T\n");
        }
    }
}

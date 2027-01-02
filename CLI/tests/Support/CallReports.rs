use super::{Assertion, Bundle, Failure, Fatal, Files, Graphics, Key, Random, selected};

#[test]
fn eachCallRuleReadsOnlyItsSeverityAndNeverWritesTheInputOrProfile() {
    for (check, trigger, control, column) in [
        (&Random, "arc4random()", "Int.random(in: 0...2)", 1),
        (
            &Graphics,
            "UIGraphicsEndImageContext()",
            "renderer.image()",
            1,
        ),
        (&Failure, "XCTFail()", "XCTFail(\"reason\")", 1),
        (&Fatal, "fatalError(\"\")", "fatalError(\"reason\")", 1),
        (&Assertion, "assert(false)", "assert(value)", 1),
        (&Key, "NSLocalizedString(k)", "NSLocalizedString(\"k\")", 19),
        (
            &Bundle,
            "NSLocalizedString(\"k\")",
            "NSLocalizedString(k, bundle: .main)",
            1,
        ),
    ] {
        let rule = format!("lint/{}", check.name);
        for (setting, level, jsonLevel, status) in [
            ("\"error\"", "error", "Error", 2),
            ("{ severity = \"wArNiNg\" }", "warning", "Warning", 0),
            ("{ severity = \"ERROR\" }", "error", "Error", 2),
        ] {
            let profile = format!(
                "schema = 1\n[lint]\nrules = []\n[lint.settings]\n{} = {setting}\n",
                check.name
            );
            let message = format!(
                "A:1:{column}: {level}: {} Violation: {} ({})\n",
                check.title, check.message, check.identifier
            );
            let record = format!(
                "[{{\"file\":\"A\",\"line\":1,\"reason\":\"{}\",\"rule_id\":\"{}\",\"character\":{column},\"severity\":\"{jsonLevel}\",\"type\":\"{}\"}}]\n",
                check.message, check.identifier, check.title
            );
            for (source, expected, text, json) in [
                (trigger, status, message, record),
                (control, 0, String::new(), "[]\n".into()),
            ] {
                let files = Files::new(&[("style", &profile), ("A", source)], None);
                assert_eq!(
                    selected(
                        &files,
                        &["check", "--rule", &rule, "--config", "style", "A", "A"]
                    ),
                    (expected, text, String::new())
                );
                assert_eq!(
                    selected(
                        &files,
                        &[
                            "check",
                            "--reporter",
                            "json",
                            "--rule",
                            &rule,
                            "--config",
                            "style",
                            "A"
                        ]
                    ),
                    (expected, json, String::new())
                );
                for _ in 0..2 {
                    assert_eq!(
                        selected(&files, &["fix", "--config", "style", "--rule", &rule, "A"]),
                        (0, String::new(), String::new())
                    );
                }
                assert_eq!(files.contents("style"), profile);
                assert_eq!(files.contents("A"), source);
                assert_eq!(
                    files.calls(),
                    [
                        "read style",
                        "read A",
                        "read style",
                        "read A",
                        "read style",
                        "read A",
                        "read style",
                        "read A"
                    ]
                );
            }
        }
    }
}

#[test]
fn reportsPreserveSourceOrderAndUseTheirOwnLineAndColumnUnits() {
    let source =
        "let _ = \"π🙂\"; arc4random()\r\nlet _ = \"π🙂\"; drand48()\r_ = arc4random_uniform(5)\n";
    let files = Files::new(&[("A", source)], None);
    let args = ["check", "--rule", "lint/legacyRandom", "A"];
    let xcode = concat!(
        "A:1:19: warning: Legacy Random Violation: Prefer using `type.random(in:)` over legacy functions (legacy_random)\n",
        "A:2:19: warning: Legacy Random Violation: Prefer using `type.random(in:)` over legacy functions (legacy_random)\n",
        "A:3:5: warning: Legacy Random Violation: Prefer using `type.random(in:)` over legacy functions (legacy_random)\n"
    );
    assert_eq!(selected(&files, &args), (0, xcode.into(), String::new()));
    let json = concat!(
        r#"[{"file":"A","line":1,"reason":"Prefer using `type.random(in:)` over legacy functions","rule_id":"legacy_random","character":16,"severity":"Warning","type":"Legacy Random"},"#,
        r#"{"file":"A","line":3,"reason":"Prefer using `type.random(in:)` over legacy functions","rule_id":"legacy_random","character":16,"severity":"Warning","type":"Legacy Random"},"#,
        r#"{"file":"A","line":4,"reason":"Prefer using `type.random(in:)` over legacy functions","rule_id":"legacy_random","character":5,"severity":"Warning","type":"Legacy Random"}]"#,
        "\n"
    );
    assert_eq!(
        selected(
            &files,
            &[
                "check",
                "--rule",
                "lint/legacyRandom",
                "--reporter",
                "json",
                "A"
            ]
        ),
        (0, json.into(), String::new())
    );
    assert_eq!(files.contents("A"), source);
    assert_eq!(files.calls(), ["read A", "read A"]);
}

#[test]
fn anInvalidProfileStopsBeforeSourceAccessAndAnInvalidSeverityWarnsOnlyOnce() {
    let profile = "schema = 1\n[lint.settings]\nxctfailMessage = \"invalid\"\n";
    let files = Files::new(
        &[
            ("bad", "schema = 1\n[lint]\nrules = [\"typo\"]\n"),
            ("invalid", profile),
            ("A", "XCTFail()\n"),
            ("B", "XCTFail(\"here\")\n"),
        ],
        None,
    );
    for mode in ["check", "fix"] {
        assert_eq!(
            selected(
                &files,
                &[
                    mode,
                    "--config",
                    "bad",
                    "--rule",
                    "lint/xctfailMessage",
                    "A"
                ]
            ),
            (
                2,
                String::new(),
                "bad: error: Unknown lint rule typo.\n".into()
            )
        );
    }
    assert_eq!(files.calls(), ["read bad", "read bad"]);
    let warning =
        "warning: Invalid configuration for 'xctfail_message' rule. Falling back to default.\n";
    let warningText = "A:1:1: warning: XCTFail Message Violation: An XCTFail call should include a description of the assertion (xctfail_message)\n";
    let args = [
        "check",
        "--config",
        "invalid",
        "--rule",
        "lint/xctfailMessage",
        "A",
        "B",
        "A",
    ];
    assert_eq!(
        selected(&files, &args),
        (0, warningText.into(), warning.into())
    );
    assert_eq!(files.calls(), ["read invalid", "read A", "read B"]);
}

#[test]
fn aSourceErrorDiscardsPartialFindingsAndDoesNotLeakAcrossInputPaths() {
    for rule in [
        &Random, &Graphics, &Failure, &Fatal, &Assertion, &Key, &Bundle,
    ] {
        let selectedRule = format!("lint/{}", rule.name);
        let broken = "arc4random()\n/*";
        let guarded = "// swiftlint:disable all\nXCTFail()\n";
        let good = "let message = \"// swiftlint:disable all\"\n";
        for mode in ["check", "fix"] {
            let files = Files::new(&[("A", broken), ("B", guarded), ("C", good)], None);
            let errors = concat!(
                "A:2:1: error: Unterminated block comment at byte 13\n",
                "B: error: Unsupported rule directive in a comment\n",
                "D: error: Missing\n"
            );
            assert_eq!(
                selected(
                    &files,
                    &[mode, "--rule", &selectedRule, "A", "B", "C", "D", "A"]
                ),
                (2, String::new(), errors.into())
            );
            assert_eq!(files.calls(), ["read A", "read B", "read C", "read D"]);
            assert_eq!(files.contents("A"), broken);
            assert_eq!(files.contents("B"), guarded);
            assert_eq!(files.contents("C"), good);
        }
    }
}

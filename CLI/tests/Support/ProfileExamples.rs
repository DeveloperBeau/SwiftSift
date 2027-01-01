use super::{Files, selected};

const Defaults: &str = include_str!("../../../Examples/Configuration/Defaults.toml");
const Minimal: &str = include_str!("../../../Examples/Configuration/Minimal.toml");
const Tabs: &str = include_str!("../../../Examples/Configuration/Tabs.toml");

#[test]
fn theShortProfilesListOnlyTheirChosenRulesAndRecoverAfterAnInvalidName() {
    let broken = Tabs.replace("\"wrap\"", "\"unknown\"");
    let files = Files::new(
        &[("Spaces", Minimal), ("Tabs", Tabs), ("Broken", &broken)],
        None,
    );
    let spaces = concat!(
        "lint/forceCast\nlint/indentationWidth\nlint/lineLength\n",
        "lint/trailingNewline\nformat/indent\nformat/wrap\n"
    );
    let tabs =
        "lint/forceCast\nlint/lineLength\nlint/trailingNewline\nformat/indent\nformat/wrap\n";
    for (path, status, names, error) in [
        ("Spaces", 0, spaces, ""),
        (
            "Broken",
            2,
            "",
            "Broken: error: Unknown format rule unknown.\n",
        ),
        ("Tabs", 0, tabs, ""),
        ("Spaces", 0, spaces, ""),
    ] {
        assert_eq!(
            selected(&files, &["rules", "--config", path]),
            (status, names.into(), error.into())
        );
        assert_eq!(files.calls(), [format!("read {path}")]);
    }
}

#[test]
fn eachExampleDeterminesTheXcodeLevelAndStatusWithoutChangingTheFile() {
    let files = Files::new(
        &[
            ("Defaults", Defaults),
            ("Spaces", Minimal),
            ("Tabs", Tabs),
            ("Cast.swift", "x as! T"),
            ("Clean.swift", "x as? T\n"),
        ],
        None,
    );
    for (profile, cast, ending) in [
        ("Defaults", "error", "warning"),
        ("Spaces", "warning", "error"),
        ("Tabs", "warning", "error"),
        ("Defaults", "error", "warning"),
    ] {
        for (rule, level, message, column) in [
            (
                "lint/forceCast",
                cast,
                "Force Cast Violation: Force casts should be avoided (force_cast)",
                3,
            ),
            (
                "lint/trailingNewline",
                ending,
                "Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)",
                1,
            ),
        ] {
            let check = |file| {
                selected(
                    &files,
                    &["check", "--config", profile, "--rule", rule, "--", file],
                )
            };
            let output = format!("Cast.swift:1:{column}: {level}: {message}\n");
            assert_eq!(check("Clean.swift"), (0, String::new(), String::new()));
            assert_eq!(
                check("Cast.swift"),
                (if level == "error" { 2 } else { 0 }, output, String::new())
            );
            assert_eq!(check("Clean.swift"), (0, String::new(), String::new()));
            assert_eq!(files.contents("Cast.swift"), "x as! T");
            assert_eq!(files.contents("Clean.swift"), "x as? T\n");
            assert_eq!(
                files.calls(),
                [
                    format!("read {profile}"),
                    "read Clean.swift".into(),
                    format!("read {profile}"),
                    "read Cast.swift".into(),
                    format!("read {profile}"),
                    "read Clean.swift".into(),
                ]
            );
        }
    }
}

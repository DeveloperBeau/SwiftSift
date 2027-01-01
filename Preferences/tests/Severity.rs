//! A simple severity belongs to its named rule even outside the selected list.
use Preferences::{Selection, SeveritySetting::*};

#[test]
fn anExplicitRuleRetainsItsSeverityOutsideTheSelectedList() {
    let text = r#"
schema = 1
[lint]
rules = []
excluded = ["File.swift"]
[format.settings]
fallthrough = "warning"
[lint.settings]
forceTry = "Warning"
forceCast = { severity = 'error', other = false }
fallthrough = { severity = 'ERROR' }
leadingWhitespace = { severity = [] }
"#;
    for profile in [None, Some(text), Some("schema=1"), Some(text)] {
        let resolved = Selection::resolve(profile).unwrap();
        let expected = if profile == Some(text) {
            assert!(resolved.lint().is_empty());
            [warning, error, error, invalid, inherited]
        } else {
            [inherited; 5]
        };
        assert_eq!(
            [
                "forceTry",
                "forceCast",
                "fallthrough",
                "leadingWhitespace",
                "trailingNewline"
            ]
            .map(|name| resolved.severity(name)),
            expected,
        );
        for spelling in [
            "forcetry",
            "lint/forceTry",
            "force_try",
            "forceTry ",
            " forceTry",
            "forceTry\t",
            "\u{a0}forceTry",
            "",
        ] {
            assert_eq!(resolved.severity(spelling), inherited);
            assert_eq!(resolved.severity("forceTry"), expected[0]);
        }
    }
}

#[test]
fn missingSeverityInAPresentEntryIsInvalid() {
    for entry in [
        "{}",
        "{ Severity = 'warning' }",
        "{ severity = 0 }",
        "{ severity = false }",
        "{ severity = ['error'] }",
        "{severity = { severity = 'error' }}",
        "{ other = 'warning' }",
        "1",
        "false",
        "['error']",
        "''",
        "'Error '",
        "' warning'",
        "'Warning '",
        "' error'",
        "{' severity'='warning'}",
        "{'severity '='error'}",
        "'warn'",
        "'errör'",
        "'error\\n'",
        "\"error\\u0000\"",
        "'error.warning'",
    ] {
        for (value, expected) in [
            ("'error'", error),
            (entry, invalid),
            ("{severity='Warning'}", warning),
        ] {
            let text = format!("schema=1\n[lint.settings]\nforceTry={value}");
            let profile = Selection::resolve(Some(&text)).unwrap();
            assert_eq!(profile.severity("forceTry"), expected, "{text:?}");
            assert_eq!(profile.severity("forceCast"), inherited);
        }
    }
}

#[test]
fn everyASCIICaseCombinationAndInsertedScalarHasAnIndependentResult() {
    for (name, expected) in [("warning", warning), ("error", error)] {
        for bits in 0..1usize << name.len() {
            let spelling: String = name
                .chars()
                .enumerate()
                .map(|(index, value)| {
                    if bits & (1 << index) == 0 {
                        value
                    } else {
                        value.to_ascii_uppercase()
                    }
                })
                .collect();
            for at in 0..=spelling.len() {
                let mut invalidName = spelling.clone();
                invalidName.insert(at, 'π');
                let text = format!(
                    "schema=1\r\n[lint.settings]\r\nforceCast='{spelling}'\r\nforceTry={{severity='{invalidName}'}}\r\nfallthrough={{severity='{spelling}'}}"
                );
                let profile = Selection::resolve(Some(&text)).unwrap();
                assert_eq!(profile.severity("forceCast"), expected, "{text}");
                assert_eq!(profile.severity("forceTry"), invalid, "{text}");
                assert_eq!(profile.severity("fallthrough"), expected, "{text}");
            }
        }
    }
}

#[test]
fn severityLookupDoesNotBroadenTheSharedStyleSchema() {
    for name in ["openingBrace", "trailingComma"] {
        for (spelling, expected) in [
            ("warning", true),
            ("WARNING", false),
            ("warninG", false),
            ("error", true),
            ("warn", false),
            ("Error", false),
            ("erRor", false),
            ("error", true),
        ] {
            for entry in [
                format!("'{spelling}'"),
                format!("{{severity='{spelling}'}}"),
            ] {
                let text = format!("schema=1\n[lint.settings]\n{name}={entry}");
                assert_eq!(
                    Selection::resolve(Some(&text)).is_ok(),
                    expected,
                    "{text:?}"
                );
            }
        }
        let text = format!("schema=1\n[lint.settings]\n{name}={{severity={{severity='warning'}}}}");
        assert_eq!(
            Selection::resolve(Some(&text)).unwrap_err(),
            format!("Invalid {name} setting severity.")
        );
    }
}

#[test]
fn simpleSeverityRetainsTheDecodedSpellingAndExactKey() {
    for separator in ["\n", "\r\n"] {
        let text = [
            "schema=1",
            "[lint.settings]",
            r#""force\u0054ry"={ "sever\u0069ty" = "\u0057arNing", note = 2 }"#,
            r#"forceCast = "\u0045RRoR""#,
            "fallthrough = { severity = 'warning', Severity = false }",
            "leadingWhitespace = { severity = 'error', nested = { severity = 'warning' } }",
            r#"trailingNewline = "war\nning""#,
        ]
        .join(separator);
        let selection = Selection::resolve(Some(&text)).unwrap();
        assert_eq!(selection.severity("forceTry"), warning);
        assert_eq!(selection.severity("forceCast"), error);
        assert_eq!(selection.severity("fallthrough"), warning);
        assert_eq!(selection.severity("leadingWhitespace"), error);
        assert_eq!(selection.severity("trailingNewline"), invalid);
        assert_eq!(selection.severity("ForceTry"), inherited);
        assert_eq!(selection.severity("ForceCast"), inherited);
        assert_eq!(selection.severity("forceTry"), warning);
    }
}

#[test]
fn unknownKeysAndAnalyzerNamesNeverSupplyASimpleLintSetting() {
    let text = r#"schema=1
[lint.settings]
force_try = "warning"
ForceTry = "error"
unusedImport = "error"
linebreaks = "error"
linebreakAtEndOfFile = { severity = "warning" }
trailingCommas = "warning"
"lint/forceTry" = "error"
forceCast = "warning"
[format.settings]
forceTry = "error""#;
    let profile = Selection::resolve(Some(text)).unwrap();
    for key in [
        "force_try",
        "forceTry",
        "ForceTry",
        "unusedImport",
        "linebreaks",
        "linebreakAtEndOfFile",
        "trailingCommas",
        "lint/forceTry",
    ] {
        assert_eq!(profile.severity(key), inherited, "{key}");
        assert_eq!(profile.severity("forceCast"), warning);
    }
}

#[test]
fn paddingNeverChangesAnExactSelectionOrLevel() {
    for (name, expected) in [("warning", warning), ("error", error)] {
        for edge in [
            " ", "\t", "\u{a0}", "\u{2003}", "\u{3000}", "\u{200b}", "/", "é",
        ] {
            for level in [format!("{edge}{name}"), format!("{name}{edge}")] {
                let text = format!(
                    "schema=1\n[lint.settings]\nforceCast='{level}'\nforceTry={{severity='{level}'}}\nfallthrough='{name}'"
                );
                let profile = Selection::resolve(Some(&text)).unwrap();
                assert_eq!(profile.severity("forceCast"), invalid, "{text:?}");
                assert_eq!(profile.severity("fallthrough"), expected);
                assert_eq!(profile.severity("forceTry"), invalid, "{text:?}");
                for key in [format!("{edge}fallthrough"), format!("fallthrough{edge}")] {
                    assert_eq!(profile.severity(&key), inherited, "{key:?}");
                    assert_eq!(profile.severity("fallthrough"), expected);
                }
            }
        }
    }
}

#[test]
fn extraSpacesInDecodedKeysCannotSupplyAnAbsentSetting() {
    for edge in [" ", "\u{a0}", "\u{2003}", "-", "é"] {
        for key in [format!("{edge}forceCast"), format!("forceCast{edge}")] {
            let text = format!("schema=1\n[lint.settings]\n'{key}'='error'\nforceTry='warning'");
            let profile = Selection::resolve(Some(&text)).unwrap();
            for query in ["forceCast", key.as_str()] {
                assert_eq!(profile.severity(query), inherited, "{text:?}");
                assert_eq!(profile.severity("forceTry"), warning);
            }
        }
    }
}

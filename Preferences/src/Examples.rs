//! Check the files that people copy, including the commented opt-in rules.
use super::Document::{Reader, Table, Value};
use super::{Selection, SeveritySetting};

const Defaults: &str = include_str!("../../Examples/Configuration/Defaults.toml");
const Minimal: &str = include_str!("../../Examples/Configuration/Minimal.toml");
const Tabs: &str = include_str!("../../Examples/Configuration/Tabs.toml");
const Inventory: &str = include_str!("../../Examples/RuleLab/Sources/RuleLab/Inventory.txt");

#[test]
fn theCompleteExamplePinsTheBuiltInListsAndEveryOptInHasAValidName() {
    let selected = Selection::resolve(Some(Defaults)).unwrap();
    let inherited = Selection::resolve(None).unwrap();
    assert_eq!(selected.lint().len(), 101);
    assert_eq!(selected.format().len(), 112);
    assert!(selected.analyze().is_empty());
    assert_eq!(
        selected.preferences(),
        [
            ("trailingComma", "trailingCommas"),
            ("openingBrace", "wrapMultilineStatementBraces"),
        ]
    );
    for name in ["forceCast", "forceTry"] {
        assert_eq!(selected.severity(name), SeveritySetting::error);
    }
    for name in [
        "fallthrough",
        "leadingWhitespace",
        "trailingNewline",
        "legacyRandom",
        "legacyUigraphicsFunction",
        "xctfailMessage",
        "fatalErrorMessage",
        "discouragedAssert",
        "nslocalizedstringKey",
        "nslocalizedstringRequireBundle",
    ] {
        assert_eq!(selected.severity(name), SeveritySetting::warning);
    }
    let all = Defaults.replace("    # \"", "    \"");
    let enabled = Selection::resolve(Some(&all)).unwrap();
    assert_eq!(enabled.lint().len(), 251);
    assert_eq!(enabled.analyze().len(), 5);
    assert_eq!(enabled.format().len(), 169);

    // The captured reference names use underscores for lint and preserve formatter spelling.
    assert_eq!(Inventory.lines().count(), 425);
    for line in Inventory.lines() {
        let mut columns = line.split_ascii_whitespace();
        let (family, name) = columns.next().unwrap().split_once('/').unwrap();
        let expected = columns.next() == Some("yes");
        let analyzer = columns.nth(1) == Some("yes");
        let key = name.replace('_', "");
        for profile in [&selected, &inherited] {
            let (all, active) = match (family, analyzer) {
                ("format", false) => (enabled.format(), profile.format()),
                ("lint", false) => (enabled.lint(), profile.lint()),
                ("lint", true) => (enabled.analyze(), profile.analyze()),
                _ => panic!("Unexpected family in {line}"),
            };
            let mut matches = all.iter().filter(|item| item.eq_ignore_ascii_case(&key));
            let entry = matches.next().expect("Missing native name");
            assert_eq!(matches.next(), None, "{name}");
            assert_eq!(active.contains(entry), expected, "{name}");
        }
    }
}

fn fields(value: &Value) -> &Table {
    let Value::group(values) = value else {
        panic!("Expected a settings table");
    };
    values
}

#[test]
fn indentationTabWidthAndWrappingHaveIndependentValuesInEachExample() {
    use super::Document::Value::{integer, text};
    for (profile, indent, width, wrap, error) in [
        (Minimal, integer(2), Some(integer(4)), integer(120), 160),
        (
            Tabs,
            text("tab".into()),
            Some(integer(4)),
            integer(120),
            160,
        ),
        (Defaults, integer(4), None, text("none".into()), 200),
    ] {
        let document = Reader::document(profile).unwrap();
        let format = fields(&document["format.settings"]);
        assert_eq!(format.get("indent"), Some(&indent));
        assert_eq!(format.get("tabWidth"), width.as_ref());
        assert_eq!(format.get("maxWidth"), Some(&wrap));
        let settings = fields(&document["lint.settings"]);
        let length = fields(&settings["lineLength"]);
        assert_eq!(length.get("warning"), Some(&integer(120)));
        assert_eq!(length.get("error"), Some(&integer(error)));
        if profile == Minimal {
            let spaces = fields(&settings["indentationWidth"]);
            assert_eq!(spaces.get("indentationWidth"), Some(&integer(2)));
        } else {
            assert!(!settings.contains_key("indentationWidth"));
        }
    }
}

#[test]
fn damagedNamesFailBetweenValidCopiesWithEitherLineEnding() {
    for profile in [Minimal, Tabs, Defaults] {
        for ending in ["\n", "\r\n"] {
            let valid = profile.replace('\n', ending);
            for name in ["forceCast", "lineLength", "indent", "wrap"] {
                for index in 0..=name.len() {
                    let mut invalid = name.to_string();
                    invalid.insert(index, '0');
                    let damaged =
                        valid.replacen(&format!("\"{name}\""), &format!("\"{invalid}\""), 1);
                    assert!(Selection::resolve(Some(&valid)).is_ok());
                    assert!(Selection::resolve(Some(&damaged)).is_err(), "{invalid}");
                    assert!(Selection::resolve(Some(&valid)).is_ok());
                }
            }
        }
    }
}

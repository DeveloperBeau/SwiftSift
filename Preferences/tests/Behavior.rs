//! Native names and selection precedence are independent of the installed tools.
use Preferences::Selection;
use std::collections::BTreeSet;

#[test]
fn omittedAndEmptySelectionsHaveDifferentMeaningsInEveryFamily() {
    for document in [
        None,
        Some("schema = 1"),
        Some("schema=+1\n[lint]\n[format]"),
    ] {
        let selected = Selection::resolve(document).unwrap();
        assert_eq!(selected.lint().len(), 101);
        assert_eq!(selected.format().len(), 112);
        assert!(selected.analyze().is_empty());
        for name in [
            "duplicateImports",
            "forceCast",
            "trailingComma",
            "openingBrace",
        ] {
            assert!(selected.lint().contains(name));
        }
        for name in [
            "emptyCount",
            "customRules",
            "unusedImport",
            "indentationWidth",
        ] {
            assert!(!selected.lint().contains(name));
        }
        for name in [
            "duplicateImports",
            "trailingCommas",
            "sortImports",
            "wrapMultilineStatementBraces",
        ] {
            assert!(selected.format().contains(name));
        }
        for name in ["sortedImports", "acronyms", "specifiers"] {
            assert!(!selected.format().contains(name));
        }
        assert_eq!(
            selected.preferences(),
            [
                ("trailingComma", "trailingCommas"),
                ("openingBrace", "wrapMultilineStatementBraces")
            ]
        );
    }
    let none = Selection::resolve(Some(
        "schema=1\n[lint]\nrules=[]\nanalyze=[]\n[format]\nrules=[]",
    ))
    .unwrap();
    assert!(none.lint().is_empty());
    assert!(none.analyze().is_empty());
    assert!(none.format().is_empty());
    assert!(none.preferences().is_empty());
}

#[test]
fn explicitNamesReplaceOneFamilyAndKeepAnalyzerRulesSeparate() {
    let text = "schema=1\n[lint]\nrules=['emptyCount']\nanalyze=['unusedImport','explicitSelf']";
    let selected = Selection::resolve(Some(text)).unwrap();
    assert_eq!(selected.lint(), &BTreeSet::from(["emptyCount"]));
    assert_eq!(
        selected.analyze(),
        &BTreeSet::from(["explicitSelf", "unusedImport"])
    );
    assert_eq!(selected.format().len(), 112);
    assert!(selected.preferences().is_empty());
    let selected = Selection::resolve(Some(
        "schema=1\n[format]\nrules=['sortedImports','acronyms']",
    ))
    .unwrap();
    assert_eq!(selected.lint().len(), 101);
    assert_eq!(
        selected.format(),
        &BTreeSet::from(["acronyms", "sortedImports"])
    );
    assert!(selected.preferences().is_empty());
}

#[test]
fn explicitStylesOutrankNamedRulesAndLintWinsTies() {
    for (lint, format, setting, option) in [
        (
            "trailingComma",
            "trailingCommas",
            "mandatoryComma",
            "trailingCommas='always'",
        ),
        (
            "openingBrace",
            "wrapMultilineStatementBraces",
            "ignoreMultilineTypeHeaders",
            "allman=false",
        ),
    ] {
        for left in 0..=2 {
            for right in 0..=2 {
                let mut profile = String::from("schema=1\n");
                if left == 1 {
                    profile.push_str(&format!("[lint]\nrules=['{lint}']\n"));
                }
                if left == 2 {
                    profile.push_str(&format!("[lint.settings]\n{lint}={{ {setting}=true }}\n"));
                }
                if right == 1 {
                    profile.push_str(&format!("[format]\nrules=['{format}']\n"));
                }
                if right == 2 {
                    profile.push_str(&format!("[format.settings]\n{option}\n"));
                }
                let selected = Selection::resolve(Some(&profile)).unwrap();
                let expected = match (left, right) {
                    (0, 1) | (0, 2) | (1, 2) => (format, lint),
                    _ => (lint, format),
                };
                assert!(selected.preferences().contains(&expected), "{profile}");
                assert!(!selected.preferences().contains(&(expected.1, expected.0)));
            }
        }
    }
    for severity in ["'error'", "{ severity = 'warning' }", "{}"] {
        let text = format!(
            "schema=1\n[lint.settings]\ntrailingComma={severity}\n[format]\nrules=['trailingCommas']"
        );
        let selected = Selection::resolve(Some(&text)).unwrap();
        assert_eq!(
            selected.preferences(),
            [("trailingCommas", "trailingComma")]
        );
    }
}

#[test]
fn invalidNamesScopesAndPreferencesNeverBecomeDefaultSelections() {
    for invalid in [
        "",
        "schema=0",
        "schema='1'",
        "schema=1\nversion=1",
        "schema=1\n[lint]\nonly_rules=[]",
        "schema=1\n[analyze]",
        "schema=1\n[lint]\nrules=['unusedImport']",
        "schema=1\n[lint]\nanalyze=['duplicateImports']",
        "schema=1\n[format]\nrules=['emptyCount']",
        "schema=1\n[format]\nanalyze=[]",
        "schema=1\n[lint]\nrules=['duplicate_imports']",
        "schema=1\n[format]\nrules=['SortImports']",
        "schema=1\n[lint]\nrules=[false]",
        "schema=1\n[format]\nrules='indent'",
        "schema=1\n[lint]\nrules=['emptyCount','emptyCount']",
        "schema=1\n[lint]\nrules=['']",
        "schema=1\n[format]\nincluded='code'",
        "schema=1\n[lint]\nexcluded=['']",
        "schema=1\n[lint]\nindentation=0",
        "schema=1\n[format]\nindentation=4",
        "schema=1\n[lint.settings]\ntrailingComma='loud'",
        "schema=1\n[lint.settings]\nopeningBrace={ severity=true }",
        "schema=1\n[lint.settings]\ntrailingComma={ mandatoryComma=1 }",
        "schema=1\n[lint.settings]\ntrailingComma={ ignoreMultilineTypeHeaders=true }",
        "schema=1\n[format.settings]\ntrailingCommas='sometimes'",
        "schema=1\n[format.settings]\nallman='true'",
    ] {
        assert!(Selection::resolve(Some(invalid)).is_err(), "{invalid}");
        let valid = Selection::resolve(Some("schema=1\n[format]\nrules=[]")).unwrap();
        assert!(valid.format().is_empty());
        assert_eq!(valid.lint().len(), 101);
    }
}

#[test]
fn nestingAndWorkBudgetsRejectOnlyTheFirstExcessValue() {
    let prefix = "schema=1\n[format.settings]\nother=";
    for depth in [0, 1, 15, 16, 17, 1024] {
        let text = format!("{prefix}{}false{}", "[".repeat(depth), "]".repeat(depth));
        assert_eq!(Selection::resolve(Some(&text)).is_ok(), depth <= 16);
    }
    for count in [16380, 16381, 16382] {
        let text = format!("{prefix}[{}]", "0,".repeat(count));
        assert_eq!(Selection::resolve(Some(&text)).is_ok(), count <= 16381);
    }
    let mut text = String::from("schema=1 #");
    text.push_str(&"x".repeat(1_048_576 - text.len()));
    assert!(Selection::resolve(Some(&text)).is_ok());
    text.push('x');
    assert_eq!(
        Selection::resolve(Some(&text)).unwrap_err(),
        "Configuration exceeds one MiB."
    );
}

#[test]
fn malformedDocumentsFailWithoutAcceptingAPartialList() {
    for suffix in [
        "schema=1",
        "[lint]\n[lint]",
        "[lint]\n[format]\n[lint]",
        "[lint",
        "[lint.settings.bad]",
        "[lint] trailing",
        "[lint]\nrules=['todo' 'forceTry']",
        "[lint]\nrules=['todo',",
        "[lint]\nrules=['todo']\nrules=[]",
        "[format.settings]\nx={ x=3, x=9 }",
        "[format.settings]\nx={ a=1 b=2 }",
        "[format.settings]\nx=01",
        "[format.settings]\nx=9223372036854775808",
        "[format.settings]\nx=--1",
        "[format.settings]\nx=\"\\uD800\"",
        "[format.settings]\nx=\"\\U00110000\"",
        "[format.settings]\nx=\"\\q\"",
        "[format.settings]\nx=\"\\u00ff",
        "[format.settings]\nx='unterminated",
        "[format.settings]\nx=\"\n\"",
        "[format.settings]\nx='a\u{7f}b'",
        "# bad\0comment",
        "[lint]\rrules=[]",
        "[\"lint.rules\"]",
        "[lint]\n\"\"=[]",
        "[lint]\nrules==[]",
        "[lint]\n=0",
    ] {
        let text = format!("schema=1\n{suffix}");
        assert!(Selection::resolve(Some(&text)).is_err(), "{suffix}");
    }
    assert_eq!(
        Selection::resolve(Some("schema=1\r\n[lint]\r\nrules=[]\r\nrules=[]")).unwrap_err(),
        "Repeated key at line 4."
    );
}

#[test]
fn parsedProfilesKeepCustomPatternsAndOptionsOutOfTheRuleNames() {
    let profile = r##"schema = 1
[lint]
rules = [
    "forceCast", # 'unusedDeclaration'
    'duplicateImports',
    "customRules",
]
analyze = ["unusedImport"]
included = ["Sources/Π", "Tests"]
excluded = ['Build']
indentation = 2

[patterns.printCalls]
name = "Don't print # information"
regex = "\\bprint\\s*\\("
message = "Write to a log.\nKeep the # tag."
severity = "error"

[lint.settings]
forceCast = "warning"
identifierName = { "minLength" = { error = 1, warning = 2 }, excluded = ["x", "y"] }
trailingComma = { mandatoryComma = true }

[format]
rules = ["trailingCommas", "duplicateImports"]
[format.settings]
indentStrings = false
swiftVersion = "6.0"
indent = 2
trailingCommas = "multi-element-lists"
"##;
    for ending in ["\n", "\r\n"] {
        let text = profile.replace('\n', ending);
        let result = Selection::resolve(Some(&text)).unwrap();
        assert_eq!(
            result.lint(),
            &BTreeSet::from(["customRules", "forceCast", "duplicateImports"])
        );
        assert_eq!(result.analyze(), &BTreeSet::from(["unusedImport"]));
        assert_eq!(
            result.format(),
            &BTreeSet::from(["trailingCommas", "duplicateImports"])
        );
        assert!(result.preferences().is_empty());
    }
}

#[test]
fn generatedEscapesAndCommentsCannotSmuggleExtraSelectedNames() {
    for padding in 0..=64 {
        let space = " \t".repeat(padding);
        let profile = format!(
            "schema=1\n[ \"lint\" ]\n'rules'={space}[\n{space}\"\\u0074od\\U0000006f\",# ] \"forceTry\"\r\n]\n[format]\nrules=[]"
        );
        for invalid in [
            profile.replace("\\u0074", "\\u00gg"),
            profile.replace("\\U0000006f", "\\Uffffffff"),
            profile.replace("] \"forceTry\"\r\n]", "] \"forceTry\""),
            profile.replace("\\u0074", "x"),
        ] {
            assert!(Selection::resolve(Some(&invalid)).is_err(), "{invalid}");
            let result = Selection::resolve(Some(&profile)).unwrap();
            assert_eq!(result.lint(), &BTreeSet::from(["todo"]));
            assert!(result.format().is_empty());
        }
    }
}

#[test]
fn everyASCIIByteInOneNamePositionHasAnIndependentResult() {
    for byte in 0..=127u8 {
        let name = format!("duplicat{}Imports", char::from(byte));
        let profile = format!("schema=1\n[lint]\nrules=['{name}']");
        assert_eq!(
            Selection::resolve(Some(&profile)).is_ok(),
            byte == b'e',
            "{byte}"
        );
    }
}

#[test]
fn everySupportedConflictOptionHasAnExplicitOwner() {
    for choice in ["always", "never", "collections-only", "multi-element-lists"] {
        let text = format!("schema=1\n[format.settings]\ntrailingCommas='{choice}'");
        let selected = Selection::resolve(Some(&text)).unwrap();
        assert_eq!(
            selected.preferences(),
            [
                ("trailingCommas", "trailingComma"),
                ("openingBrace", "wrapMultilineStatementBraces"),
            ]
        );
    }
    for option in [
        "ignoreMultilineTypeHeaders",
        "ignoreMultilineStatementConditions",
        "ignoreMultilineFunctionSignatures",
    ] {
        for value in ["false", "true"] {
            let profile = format!(
                "schema=1\n[format]\nrules=['wrapMultilineStatementBraces']\n[lint.settings]\nopeningBrace={{ {option}={value}, severity='error' }}"
            );
            assert_eq!(
                Selection::resolve(Some(&profile)).unwrap().preferences(),
                [("openingBrace", "wrapMultilineStatementBraces")]
            );
        }
    }
    for key in ["included", "excluded"] {
        for value in ["['A','B']", "[]"] {
            let profile = format!("schema=1\n[format]\n{key}={value}");
            assert!(Selection::resolve(Some(&profile)).is_ok());
        }
        for value in ["[null]", "[true]", "['A', 5]", "[\"A\\nB\"]"] {
            let profile = format!("schema=1\n[lint]\n{key}={value}");
            assert!(Selection::resolve(Some(&profile)).is_err());
        }
    }
}

#[test]
fn malformedValuesReportTheOffendingLineForLFAndCRLF() {
    for ending in ["\n", "\r\n"] {
        for (fragment, reason) in [
            ("name='open", "Unterminated string at line 3."),
            ("name=\"open", "Unterminated string at line 3."),
            ("name=\"text\\", "Unterminated string at line 3."),
            ("name=\"\\u03", "Unterminated string at line 3."),
            ("name=\"\\U0001F", "Unterminated string at line 3."),
            ("name=\"\\q", "Unknown escape at line 3."),
            ("name=\"\\uGGGG", "Expected a hexadecimal digit at line 3."),
            ("name=\"\\uD800", "Expected a Unicode scalar at line 3."),
            (
                "name=1\nname=[\n  'une',\n  'deux',\n]",
                "Repeated key at line 4.",
            ),
        ] {
            let document =
                format!("schema=1\n[format.settings]\n{fragment}\nother=1").replace('\n', ending);
            assert_eq!(
                Selection::resolve(Some(&document)),
                Err(reason.into()),
                "{document:?}"
            );
            let document =
                "schema=1\n[format.settings]\nname='closed'\nother=1".replace('\n', ending);
            assert!(Selection::resolve(Some(&document)).is_ok());
        }
    }
}

#[test]
fn inlineAndMixedContainersShareTheSameNestingLimit() {
    for depth in [0, 1, 15, 16, 17, 18, 32] {
        for period in [1, 2, 3] {
            let mut item = String::from("true");
            for index in 0..depth {
                item = if index % period == 0 {
                    format!("{{key={item}}}")
                } else {
                    format!("[{item}]")
                };
            }
            let text = format!("schema=1\n[format.settings]\nother={item}");
            assert_eq!(
                Selection::resolve(Some(&text)).is_ok(),
                depth <= 16,
                "{text}"
            );
        }
    }
}

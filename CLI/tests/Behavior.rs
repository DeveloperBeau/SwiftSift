//! Argument validation precedes all source access.
#[path = "Support/Closed.rs"]
mod Streams;

use Domain::{SourceReading, SourceWriting};
use Streams::Closed;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

struct Forbidden;

impl SourceReading for Forbidden {
    fn read(&self, path: &str) -> Result<String, String> {
        panic!("unexpected read of {path}")
    }
}

impl SourceWriting for Forbidden {
    fn replace(&self, path: &str, _: &str, _: &str) -> Result<(), String> {
        panic!("unexpected write to {path}")
    }
}

const Help: &str = concat!(
    "Usage: sift <check|fix> [--] <file>...\n",
    "       sift check --rule <name> [--config <file>] [--reporter xcode|json] [--] <file>...\n",
    "       sift fix --rule <name> [--config <file>] [--] <file>...\n",
    "       sift rules [--config <file>]\n",
    "       sift --help\n",
    "       sift --version\n\n",
    "Use rules to list selections and conflict preferences without checking sources.\n",
    "Select one check with --rule. Read-only checks are lint/forceCast,\n",
    "lint/forceTry, lint/fallthrough, lint/legacyRandom, lint/legacyUigraphicsFunction,\n",
    "lint/xctfailMessage, lint/fatalErrorMessage, lint/discouragedAssert,\n",
    "lint/nslocalizedstringKey and lint/nslocalizedstringRequireBundle.\n",
    "Fixable checks are lint/leadingWhitespace,\n",
    "lint/trailingNewline, format/linebreakAtEndOfFile and format/linebreaks.\n",
    "Use --config with one lint rule to read native severity settings.\n",
    "check reports findings without writing.\n",
    "fix applies verified edits and reports remaining findings.\n"
);

fn invoke(args: Vec<OsString>) -> (u8, String, String) {
    let mut output = Vec::new();
    let mut errors = Vec::new();
    let status = CLI::run(args, &Forbidden, &Forbidden, &mut output, &mut errors);
    (
        status,
        String::from_utf8(output).unwrap(),
        String::from_utf8(errors).unwrap(),
    )
}

#[test]
fn helpAndVersionWriteOnlyToStandardOutput() {
    for (arg, expected) in [
        ("--help", Help),
        ("-h", Help),
        ("--version", "sift 0.1.0\n"),
    ] {
        assert_eq!(
            invoke(vec![arg.into()]),
            (0, expected.into(), String::new())
        );
    }
}

fn expectUsage(args: Vec<OsString>, reason: &str) {
    assert_eq!(
        invoke(args),
        (2, String::new(), format!("sift: error: {reason}\n{Help}"))
    );
}

#[test]
fn incompleteAndUnknownCommandsRejectBeforeTheFirstRead() {
    let command = "Expected check, fix, rules, --help or --version.";
    let file = "Expected at least one file path.";
    let dash = "Place -- before paths that start with a dash.";
    let path = "Expected a nonempty path without control characters.";
    for (args, reason) in [
        (vec![], "Expected a command."),
        (vec![""], command),
        (vec!["--"], command),
        (vec!["Check", "A.swift"], command),
        (vec!["lint", "A.swift"], command),
        (vec!["--help", "A.swift"], command),
        (vec!["-h", "--"], command),
        (vec!["--version", "fix"], command),
        (vec!["check"], file),
        (vec!["fix"], file),
        (vec!["fix", "--"], file),
        (vec!["check", "--"], file),
        (vec!["check", "--version"], dash),
        (vec!["fix", "-"], dash),
        (vec!["fix", "A.swift", "--"], dash),
        (vec!["fix", "A.swift", "--help"], dash),
        (vec!["fix", "--", "A.swift", ""], path),
        (vec!["check", ""], path),
    ] {
        expectUsage(args.into_iter().map(OsString::from).collect(), reason);
    }
}

#[test]
fn invalidTextAnywhereInThePathListRejectsTheWholeInvocation() {
    for byte in 128..=255 {
        let invalid = OsString::from_vec(vec![b'A', byte]);
        for args in [
            vec![invalid.clone()],
            vec!["fix".into(), "A.swift".into(), invalid],
        ] {
            expectUsage(args, "Arguments must use UTF-8.");
        }
    }
    for control in (0..=31).chain(127..=159) {
        let path = format!("File{}name.swift", char::from_u32(control).unwrap());
        for mode in ["check", "fix"] {
            expectUsage(
                vec![
                    mode.into(),
                    "--".into(),
                    "Good.swift".into(),
                    path.clone().into(),
                ],
                "Expected a nonempty path without control characters.",
            );
        }
    }
}

#[test]
fn unavailableHelpOrVersionStreamsFailWithoutReadingAFile() {
    for mut stream in [Closed::duringWrite, Closed::duringFlush] {
        for arg in ["-h", "--version", "rules"] {
            let mut errors = Vec::new();
            let status = CLI::run(
                [arg.into()],
                &Forbidden,
                &Forbidden,
                &mut stream,
                &mut errors,
            );
            assert_eq!((status, errors), (2, vec![]));
        }
    }
}

#[test]
fn usageErrorsReachTheDiagnosticsStreamBeforeReturning() {
    use std::io::{self, Write};
    #[derive(Default)]
    struct Buffered {
        pending: Vec<u8>,
        received: Vec<u8>,
    }
    impl Write for Buffered {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.pending.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.received.append(&mut self.pending);
            Ok(())
        }
    }

    let mut stream = Buffered::default();
    let status = CLI::run(
        ["invalid".into()],
        &Forbidden,
        &Forbidden,
        &mut Closed::duringWrite,
        &mut stream,
    );
    assert_eq!(status, 2);
    assert_eq!(
        String::from_utf8(stream.received).unwrap(),
        format!("sift: error: Expected check, fix, rules, --help or --version.\n{Help}")
    );
    assert!(stream.pending.is_empty());
}

#[test]
fn ruleListsRequireOneOptionalConfigurationAndNoSourcePaths() {
    for args in [
        vec!["rules", "a.swift"],
        vec!["rules", "--config"],
        vec!["rules", "--config", "--"],
        vec!["rules", "--config", "-bad"],
        vec!["rules", "--config", "A", "B"],
        vec!["rules", "--config", "A", "--config", "B"],
    ] {
        expectUsage(
            args.into_iter().map(OsString::from).collect(),
            "Expected rules or rules --config <file>.",
        );
    }
    for path in ["", "path\nmore", "o\tp"] {
        expectUsage(
            vec!["rules".into(), "--config".into(), path.into()],
            "Expected a nonempty path without control characters.",
        );
    }
    expectUsage(
        vec![
            "rules".into(),
            "--config".into(),
            OsString::from_vec(vec![0xff]),
        ],
        "Arguments must use UTF-8.",
    );
}

#[test]
fn listingDefaultsNeverReadsASourceAndKeepsTheTwoConflictsVisible() {
    let (status, output, diagnostics) = invoke(vec!["rules".into()]);
    assert_eq!((status, diagnostics), (0, String::new()));
    let lines: Vec<_> = output.lines().collect();
    assert_eq!(lines.len(), 215);
    assert_eq!(lines[0], "lint/attributeNameSpacing");
    assert_eq!(lines[100], "lint/xctfailMessage");
    assert_eq!(lines[101], "format/andOperator");
    assert_eq!(lines[212], "format/yodaConditions");
    assert_eq!(
        &lines[213..],
        [
            "prefer trailingComma over trailingCommas",
            "prefer openingBrace over wrapMultilineStatementBraces"
        ]
    );
    assert!(lines[..101].windows(2).all(|p| p[0] < p[1]));
    assert!(lines[101..213].windows(2).all(|p| p[0] < p[1]));
}

#[test]
fn selectedRuleErrorsPrecedeEverySourceRead() {
    let usage = "Expected one check reporter, xcode or json.";
    let dash = "Place -- before paths that start with a dash.";
    let name = "lint/trailingNewline";
    for (args, reason) in [
        (vec!["check", "--rule"], "Expected a qualified rule name."),
        (
            vec!["fix", "--rule", "trailingNewline", "A"],
            "Unsupported rule name.",
        ),
        (
            vec!["check", "--rule", "lint/trailing_newline", "A"],
            "Unsupported rule name.",
        ),
        (
            vec!["fix", "--rule", "lint/force_cast", "A"],
            "Unsupported rule name.",
        ),
        (
            vec!["fix", "--rule", name, "--rule", name, "A"],
            "Expected a single rule.",
        ),
        (vec!["check", "--reporter"], usage),
        (vec!["check", "--reporter", "JSON", "A"], usage),
        (
            vec!["fix", "--rule", name, "--reporter", "json", "A"],
            usage,
        ),
        (
            vec!["check", "--reporter", "xcode", "--reporter", "json", "A"],
            usage,
        ),
        (
            vec!["check", "--reporter", "xcode", "A"],
            "A reporter requires an explicit rule.",
        ),
        (
            vec!["check", "--rule", name, "--reporter", "json", "--"],
            "Expected at least one file path.",
        ),
        (
            vec!["check", "--rule", name, "A", "--reporter", "json"],
            dash,
        ),
        (vec!["check", "A", "--rule", name], dash),
        (vec!["fix", "--rule", name, "A", "--"], dash),
        (
            vec!["fix", "--rule", name, "--", "A", "file\nB"],
            "Expected a nonempty path without control characters.",
        ),
    ] {
        expectUsage(args.into_iter().map(OsString::from).collect(), reason);
    }
    for flag in ["--rule", "--reporter", "--config"] {
        expectUsage(
            vec![
                "check".into(),
                flag.into(),
                OsString::from_vec(vec![255]),
                "A".into(),
            ],
            "Arguments must use UTF-8.",
        );
    }
}

#[test]
fn malformedProfileArgumentsKeepTheirSpecificReasons() {
    let name = "lint/trailingNewline";
    let profile = "Expected a single native configuration file.";
    let rule = "A configuration requires an explicit lint rule.";
    let path = "Expected a nonempty path without control characters.";
    for command in ["check", "fix"] {
        for (suffix, reason) in [
            (vec!["--config", "style", "A"], rule),
            (
                vec!["--config", "style", "--rule", "format/linebreaks", "A"],
                rule,
            ),
            (vec!["--rule", name, "--config"], profile),
            (vec!["--rule", name, "--config", "-cfg", "A"], profile),
            (vec!["--rule", name, "--config", "", "A"], path),
            (vec!["--rule", name, "--config", "a\tb", "A"], path),
            (
                vec!["--config", "cfg", "--config", "other", "--rule", name, "A"],
                profile,
            ),
            (
                vec!["--rule", name, "--config", "cfg", "--", "./cfg"],
                "The configuration cannot be a source file.",
            ),
            (
                vec!["--rule", name, "--config", "style", "--"],
                "Expected at least one file path.",
            ),
        ] {
            let mut args = vec![OsString::from(command)];
            args.extend(suffix.into_iter().map(OsString::from));
            expectUsage(args, reason);
        }
        for byte in 128..=255 {
            expectUsage(
                vec![
                    command.into(),
                    "--rule".into(),
                    name.into(),
                    "--config".into(),
                    OsString::from_vec(vec![b'p', byte]),
                    "A".into(),
                ],
                "Arguments must use UTF-8.",
            );
        }
    }
}

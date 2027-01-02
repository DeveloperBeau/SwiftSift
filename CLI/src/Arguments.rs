use crate::SelectionMode::SelectedRule;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Component, Path};

pub(super) const Usage: &str = concat!(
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
    "fix applies verified edits and reports remaining findings."
);

pub(super) enum Arguments {
    help,
    version,
    rules(Option<String>),
    check(Vec<String>, Option<SelectedRule>, bool, Option<String>),
    fix(Vec<String>, Option<SelectedRule>, Option<String>),
}

impl Arguments {
    pub(super) fn parse(
        arguments: impl IntoIterator<Item = OsString>,
    ) -> Result<Self, &'static str> {
        let mut inputs = arguments
            .into_iter()
            .map(|arg| arg.into_string().map_err(|_| "Arguments must use UTF-8."));
        let command = inputs.next().ok_or("Expected a command.")??;
        let mut paths = Vec::new();
        let mut seen = BTreeSet::new();
        match command.as_str() {
            "-h" | "--help" if inputs.next().is_none() => return Ok(Self::help),
            "--version" if inputs.next().is_none() => return Ok(Self::version),
            "rules" => {
                let Some(flag) = inputs.next() else {
                    return Ok(Self::rules(None));
                };
                let usage = "Expected rules or rules --config <file>.";
                if flag? != "--config" {
                    return Err(usage);
                }
                let file = inputs.next().ok_or(usage)??;
                if inputs.next().is_some() {
                    return Err(usage);
                }
                validateProfile(&file, usage)?;
                return Ok(Self::rules(Some(file)));
            }
            "check" | "fix" => (),
            _ => return Err("Expected check, fix, rules, --help or --version."),
        }
        let mut hasPathMarker = false;
        let mut rule = None;
        let mut reporter = None;
        let mut configuration = None;
        while let Some(argument) = inputs.next() {
            let path = argument?;
            if !hasPathMarker && paths.is_empty() {
                match path.as_str() {
                    "--" => {
                        hasPathMarker = true;
                        continue;
                    }
                    "--rule" => {
                        if rule.is_some() {
                            return Err("Expected a single rule.");
                        }
                        let name = inputs.next().ok_or("Expected a qualified rule name.")??;
                        rule = Some(SelectedRule::named(&name).ok_or("Unsupported rule name.")?);
                        continue;
                    }
                    "--config" => {
                        let usage = "Expected a single native configuration file.";
                        let file = inputs.next().ok_or(usage)??;
                        if configuration.is_some() {
                            return Err(usage);
                        }
                        validateProfile(&file, usage)?;
                        configuration = Some(file);
                        continue;
                    }
                    "--reporter" => {
                        let usage = "Expected one check reporter, xcode or json.";
                        if command != "check" || reporter.is_some() {
                            return Err(usage);
                        }
                        reporter = Some(match inputs.next().ok_or(usage)??.as_str() {
                            "json" => true,
                            "xcode" => false,
                            _ => return Err(usage),
                        });
                        continue;
                    }
                    _ => (),
                }
            }
            if !hasPathMarker && path.starts_with('-') {
                return Err("Place -- before paths that start with a dash.");
            }
            validatePath(&path)?;
            if seen.insert(path.clone()) {
                paths.push(path);
            }
        }
        if reporter.is_some() && rule.is_none() {
            return Err("A reporter requires an explicit rule.");
        }
        if let Some(file) = &configuration {
            if rule.and_then(SelectedRule::title).is_none() {
                return Err("A configuration requires an explicit lint rule.");
            }
            if paths
                .iter()
                .any(|path| components(path).eq(components(file)))
            {
                return Err("The configuration cannot be a source file.");
            }
        }
        if paths.is_empty() {
            return Err("Expected at least one file path.");
        }
        Ok(if command == "check" {
            Self::check(paths, rule, reporter.unwrap_or(false), configuration)
        } else {
            Self::fix(paths, rule, configuration)
        })
    }
}

fn validatePath(path: &str) -> Result<(), &'static str> {
    if path.is_empty() || path.chars().any(char::is_control) {
        return Err("Expected a nonempty path without control characters.");
    }
    Ok(())
}

fn validateProfile(path: &str, usage: &'static str) -> Result<(), &'static str> {
    if path.starts_with('-') {
        return Err(usage);
    }
    validatePath(path)
}

// Discard only syntax that cannot change the target. Parent components can cross a symlink.
fn components(path: &str) -> impl Iterator<Item = Component<'_>> {
    Path::new(path)
        .components()
        .filter(|part| *part != Component::CurDir)
}

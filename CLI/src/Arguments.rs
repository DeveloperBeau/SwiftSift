use crate::SelectionMode::SelectedRule;
use std::collections::BTreeSet;
use std::ffi::OsString;

pub(super) const Usage: &str = concat!(
    "Usage: sift <check|fix> [--] <file>...\n",
    "       sift check --rule <name> [--reporter xcode|json] [--] <file>...\n",
    "       sift fix --rule <name> [--] <file>...\n",
    "       sift rules [--config <file>]\n",
    "       sift --help\n",
    "       sift --version\n\n",
    "Use rules to list selections and conflict preferences without checking sources.\n",
    "Select one check with --rule. Read-only checks are lint/forceCast,\n",
    "lint/forceTry and lint/fallthrough. Fixable checks are lint/leadingWhitespace,\n",
    "lint/trailingNewline, format/linebreakAtEndOfFile and format/linebreaks.\n",
    "check reports findings without writing.\n",
    "fix applies verified edits and reports remaining findings."
);

pub(super) enum Arguments {
    help,
    version,
    rules(Option<String>),
    check(Vec<String>, Option<SelectedRule>, bool),
    fix(Vec<String>, Option<SelectedRule>),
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
                if inputs.next().is_some() || file.starts_with('-') {
                    return Err(usage);
                }
                validatePath(&file)?;
                return Ok(Self::rules(Some(file)));
            }
            "check" | "fix" => (),
            _ => return Err("Expected check, fix, rules, --help or --version."),
        }
        let mut hasPathMarker = false;
        let mut rule = None;
        let mut reporter = None;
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
        if paths.is_empty() {
            return Err("Expected at least one file path.");
        }
        Ok(if command == "check" {
            Self::check(paths, rule, reporter.unwrap_or(false))
        } else {
            Self::fix(paths, rule)
        })
    }
}

fn validatePath(path: &str) -> Result<(), &'static str> {
    if path.is_empty() || path.chars().any(char::is_control) {
        return Err("Expected a nonempty path without control characters.");
    }
    Ok(())
}

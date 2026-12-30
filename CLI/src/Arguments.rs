use std::collections::BTreeSet;
use std::ffi::OsString;

pub(super) const Usage: &str = concat!(
    "Usage: sift <check|fix> [--] <file>...\n",
    "       sift --help\n",
    "       sift --version\n\n",
    "check reports findings without writing.\n",
    "fix applies verified assignment spacing and reports remaining findings."
);

pub(super) enum Arguments {
    help,
    version,
    check(Vec<String>),
    fix(Vec<String>),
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
            "check" | "fix" => (),
            _ => return Err("Expected check, fix, --help or --version."),
        }
        let mut hasPathMarker = false;
        for (index, argument) in inputs.enumerate() {
            let path = argument?;
            if index == 0 && path == "--" {
                hasPathMarker = true;
                continue;
            }
            if !hasPathMarker && path.starts_with('-') {
                return Err("Place -- before paths that start with a dash.");
            }
            if path.is_empty() || path.chars().any(char::is_control) {
                return Err("Expected a nonempty path without control characters.");
            }
            if seen.insert(path.clone()) {
                paths.push(path);
            }
        }
        if paths.is_empty() {
            return Err("Expected at least one file path.");
        }
        Ok(if command == "check" {
            Self::check(paths)
        } else {
            Self::fix(paths)
        })
    }
}

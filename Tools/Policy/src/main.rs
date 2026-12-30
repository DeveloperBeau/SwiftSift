mod Architecture;
mod Documentation;
mod Naming;
mod Policy;

use std::fs;
use std::path::{Path, PathBuf};

enum Entry {
    directory,
    file,
    link,
    other,
}

trait SourceReading: Sync {
    fn entries(&self, directory: &Path) -> Result<Vec<(PathBuf, Entry)>, String>;
    fn read(&self, path: &Path) -> Result<String, String>;
}

struct LocalFiles;

impl SourceReading for LocalFiles {
    fn entries(&self, directory: &Path) -> Result<Vec<(PathBuf, Entry)>, String> {
        fs::read_dir(directory)
            .map_err(|e| e.to_string())?
            .map(|item| {
                let entry = item.map_err(|e| e.to_string())?;
                let kind = entry.file_type().map_err(|e| e.to_string())?;
                let entryType = if kind.is_symlink() {
                    Entry::link
                } else if kind.is_dir() {
                    Entry::directory
                } else if kind.is_file() {
                    Entry::file
                } else {
                    Entry::other
                };
                Ok((entry.path(), entryType))
            })
            .collect()
    }
    fn read(&self, path: &Path) -> Result<String, String> {
        fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn isSwiftOutput(name: &str, kind: &Entry) -> bool {
    let Some((package, output)) = name.rsplit_once('/') else {
        return false;
    };
    matches!(kind, Entry::directory)
        && matches!(
            package,
            "Examples/RuleLab"
                | "Examples/Airbnb"
                | "Examples/Infinum"
                | "Examples/Kodeco"
                | "Examples/Linter"
                | "Examples/Formatter"
        )
        && matches!(output, ".build" | ".swiftpm")
}

fn inspect(source: &impl SourceReading, root: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    let mut paths = std::collections::BTreeSet::new();
    let mut directories = vec![root.to_owned()];
    while let Some(directory) = directories.pop() {
        for (path, kind) in source.entries(&directory)? {
            let name = path
                .strip_prefix(root)
                .map_err(|_| "outside root")?
                .to_str()
                .ok_or("non-UTF8 path")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            if isSwiftOutput(&name, &kind)
                || matches!(name.as_str(), ".git" | "target")
                || name.strip_suffix("/target").is_some_and(|parent| {
                    Policy::Modules.iter().any(|module| module.folder == parent)
                })
            {
                continue;
            }
            match kind {
                Entry::link => return Err(format!("unsupported link {name}")),
                Entry::directory => directories.push(path),
                Entry::file => {
                    if name.ends_with(".rs")
                        || (name != "Cargo.toml" && path.ends_with("Cargo.toml"))
                    {
                        files.push((name.clone(), path));
                    }
                    paths.insert(name);
                }
                Entry::other
                    if name.ends_with(".rs")
                        || path.ends_with("Cargo.toml")
                        || name.ends_with(".md") =>
                {
                    return Err(format!("unexpected file {name}"));
                }
                _ => (),
            }
        }
    }
    files.sort();
    Policy::auditWith(&files, &Policy::Modules, &|path| source.read(path))?;
    if !paths.contains("Cargo.toml") {
        return Err("missing Cargo.toml".into());
    }
    Architecture::checkWorkspace(&source.read(&root.join("Cargo.toml"))?, &Policy::Modules)?;
    Documentation::audit(&paths, &Policy::Modules.map(|module| module.name), |name| {
        source.read(&root.join(name))
    })
}

fn main() -> std::process::ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let (status, message) = Policy::outcome(inspect(&LocalFiles, root));
    eprintln!("{message}");
    std::process::ExitCode::from(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    // This independent fixture lists the expected public product modules.
    const Products: [&str; 11] = [
        "Entities",
        "Domain",
        "Lexer",
        "Parser",
        "Rules",
        "EditSafety",
        "LocalFiles",
        "Check",
        "Fix",
        "CLI",
        "Preferences",
    ];

    struct Fixture<'a>(&'a str);

    impl SourceReading for Fixture<'_> {
        fn entries(&self, directory: &Path) -> Result<Vec<(PathBuf, Entry)>, String> {
            match directory.to_str().unwrap() {
                "repo" if self.0 == "nested" => {
                    Ok(vec![(directory.join("Other"), Entry::directory)])
                }
                "repo/Other" => Ok(vec![(directory.join("target"), Entry::directory)]),
                "repo/Other/target" => Ok(vec![(directory.join("Hidden.rs"), Entry::file)]),
                "repo" => {
                    let mut entries = vec![
                        (directory.join("target"), Entry::directory),
                        (
                            directory.join(if self.0 == "absent" {
                                "note"
                            } else {
                                "Cargo.toml"
                            }),
                            Entry::file,
                        ),
                        (directory.join("README.md"), Entry::file),
                        (
                            directory.join("standards.md"),
                            if self.0 == "pipeDoc" {
                                Entry::other
                            } else {
                                Entry::file
                            },
                        ),
                        (directory.join("Documentation"), Entry::directory),
                        (directory.join("Tools"), Entry::directory),
                        (directory.join("Examples"), Entry::directory),
                        (directory.join(".git"), Entry::directory),
                    ];
                    entries
                        .extend(Products.map(|folder| (directory.join(folder), Entry::directory)));
                    Ok(entries)
                }
                "repo/Documentation" => Ok(vec![
                    (directory.join("Architecture"), Entry::directory),
                    (directory.join("Learnings"), Entry::directory),
                ]),
                "repo/Documentation/Architecture" | "repo/Documentation/Learnings" => {
                    let mut entries = vec![
                        (directory.join("README.md"), Entry::file),
                        (directory.join("Policy.md"), Entry::file),
                        (directory.join("RustSyntax.md"), Entry::file),
                    ];
                    entries.extend(
                        Products
                            .map(|folder| (directory.join(format!("{folder}.md")), Entry::file)),
                    );
                    Ok(entries)
                }
                "repo/Examples" => Ok(vec![(directory.join("RuleLab"), Entry::directory)]),
                "repo/Examples/RuleLab" => Ok(vec![
                    (
                        directory.join(".build"),
                        if self.0 == "linkedOutput" {
                            Entry::link
                        } else {
                            Entry::directory
                        },
                    ),
                    (directory.join(".swiftpm"), Entry::directory),
                    (directory.join("Sources"), Entry::directory),
                ]),
                "repo/Examples/RuleLab/Sources" if self.0 == "hiddenSource" => {
                    Ok(vec![(directory.join(".build"), Entry::directory)])
                }
                "repo/Examples/RuleLab/Sources" => Ok(vec![]),
                "repo/Examples/RuleLab/Sources/.build" => {
                    Ok(vec![(directory.join("Hidden.rs"), Entry::file)])
                }
                "repo/Tools" => Ok(vec![
                    (directory.join("Policy"), Entry::directory),
                    (directory.join("RustSyntax"), Entry::directory),
                ]),
                name if name == "repo/Tools/RustSyntax"
                    || name
                        .strip_prefix("repo/")
                        .is_some_and(|part| Products.contains(&part)) =>
                {
                    Ok(vec![
                        (directory.join("target"), Entry::directory),
                        (directory.join("Cargo.toml"), Entry::file),
                    ])
                }
                "repo/Tools/Policy" => Ok(vec![
                    (directory.join("target"), Entry::directory),
                    (directory.join("Cargo.toml"), Entry::file),
                    (directory.join("src"), Entry::directory),
                    (directory.join("notes.md"), Entry::file),
                ]),
                "repo/Tools/Policy/src" => match self.0 {
                    "list" => Err("cannot list".into()),
                    _ => Ok(vec![(
                        directory.join("main.rs"),
                        match self.0 {
                            "link" => Entry::link,
                            "pipe" => Entry::other,
                            _ => Entry::file,
                        },
                    )]),
                },
                _ => panic!("unexpected directory"),
            }
        }
        fn read(&self, path: &Path) -> Result<String, String> {
            match path.file_name().unwrap().to_str().unwrap() {
                "README.md" if path == Path::new("repo/README.md") => match self.0 {
                    "broken" => Ok("[guide](missing.md)".into()),
                    "unreadable" => Err("cannot read guide".into()),
                    _ => Ok("[guide](standards.md)".into()),
                },
                "README.md" => Ok(format!(
                    "[policy](Policy.md) [visitor](RustSyntax.md) {}",
                    Products
                        .map(|name| format!("[{name}]({name}.md)"))
                        .join(" ")
                )),
                "Policy.md" => Ok(
                    "# Policy\n## Acronym register\nURL HTML HTTP JSON SDK API CLI UUID ID".into(),
                ),
                "RustSyntax.md" | "standards.md" => Ok(String::new()),
                file if file
                    .strip_suffix(".md")
                    .is_some_and(|name| Products.contains(&name)) =>
                {
                    Ok(String::new())
                }
                "Cargo.toml" if path == Path::new("repo/Cargo.toml") => match self.0 {
                    "invalid" => Ok("[workspace]".into()),
                    "locked" => Err("cannot read workspace".into()),
                    _ => Ok(format!(
                        "[workspace]\nresolver = \"3\"\nmembers = {Products:?}\nexclude = [\"Tools/Policy\", \"Tools/RustSyntax\"]"
                    )),
                },
                "Cargo.toml"
                    if path
                        .parent()
                        .and_then(Path::file_name)
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| Products.contains(&name)) =>
                {
                    let name = path
                        .parent()
                        .unwrap()
                        .file_name()
                        .unwrap()
                        .to_str()
                        .unwrap();
                    if name == "CLI" {
                        return Ok("[package]\nname = \"CLI\"\nautobins = false\n[[bin]]\nname = \"sift\"\npath = \"src/main.rs\"".into());
                    }
                    Ok(format!("[package]\nname = \"{name}\""))
                }
                "Cargo.toml" if path.ends_with("RustSyntax/Cargo.toml") => {
                    Ok("[package]\nname = \"RustSyntax\"".into())
                }
                "Cargo.toml" => Ok("[package]\nname = \"Policy\"".into()),
                "main.rs" if self.0 == "read" => Err("cannot read".into()),
                "main.rs" => Ok(self.0.into()),
                _ => panic!("unexpected read"),
            }
        }
    }

    #[test]
    fn onlyRealSwiftPackageOutputDirectoriesAreSkipped() {
        for package in [
            "RuleLab",
            "Airbnb",
            "Infinum",
            "Kodeco",
            "Linter",
            "Formatter",
        ] {
            for leaf in [".build", ".swiftpm"] {
                let output = format!("Examples/{package}/{leaf}");
                assert!(isSwiftOutput(&output, &Entry::directory), "{output}");
                for kind in [Entry::file, Entry::other, Entry::link] {
                    assert!(!isSwiftOutput(&output, &kind));
                }
                for index in 0..=96 {
                    for name in [
                        format!("Examples/{package}{index}/{leaf}"),
                        format!("{output}{index}"),
                        format!("Examples/{package}/Source{index}/{leaf}"),
                        format!("Other{index}/{package}/{leaf}"),
                    ] {
                        assert!(!isSwiftOutput(&name, &Entry::directory), "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn discoveryReportsFailuresAndSkipsGeneratedFiles() {
        for (input, expected) in [
            ("fn main() {}", (0, "Policy passed")),
            ("absent", (1, "missing Cargo.toml")),
            ("locked", (1, "cannot read workspace")),
            (
                "invalid",
                (1, "Cargo.toml: expected the registered workspace"),
            ),
            ("nested", (1, "unregistered file Other/target/Hidden.rs")),
            ("broken", (1, "README.md: invalid link missing.md")),
            ("pipeDoc", (1, "unexpected file standards.md")),
            ("unreadable", (1, "cannot read guide")),
            ("link", (1, "unsupported link Tools/Policy/src/main.rs")),
            (
                "linkedOutput",
                (1, "unsupported link Examples/RuleLab/.build"),
            ),
            (
                "hiddenSource",
                (
                    1,
                    "unregistered file Examples/RuleLab/Sources/.build/Hidden.rs",
                ),
            ),
            ("pipe", (1, "unexpected file Tools/Policy/src/main.rs")),
            ("read", (1, "cannot read")),
            ("list", (1, "cannot list")),
            (
                "fn bad_name() {}",
                (1, "Tools/Policy/src/main.rs: invalid name bad_name"),
            ),
            (
                "use Disk;",
                (1, "Tools/Policy/src/main.rs: undeclared import Disk"),
            ),
        ] {
            assert_eq!(
                Policy::outcome(inspect(&Fixture(input), Path::new("repo"))),
                (expected.0, expected.1.into()),
                "{input}"
            );
        }
    }
}

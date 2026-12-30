mod Architecture;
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

fn inspect(source: &impl SourceReading, root: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    let mut directories = vec![root.to_owned()];
    while let Some(directory) = directories.pop() {
        for (path, kind) in source.entries(&directory)? {
            let name = path
                .strip_prefix(root)
                .map_err(|_| "outside root")?
                .to_str()
                .ok_or("non-UTF8 path")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            if matches!(
                name.as_str(),
                ".git" | "Tools/Policy/target" | "Tools/RustSyntax/target"
            ) {
                continue;
            }
            match kind {
                Entry::link => return Err(format!("unsupported link {name}")),
                Entry::directory => directories.push(path),
                _ if name.ends_with(".rs") || path.ends_with("Cargo.toml") => {
                    if !matches!(kind, Entry::file) {
                        return Err(format!("unexpected file {name}"));
                    }
                    files.push((name, path));
                }
                _ => (),
            }
        }
    }
    files.sort();
    Policy::auditWith(&files, &Policy::Modules, &|path| source.read(path))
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

    struct Fixture<'a>(&'a str);

    impl SourceReading for Fixture<'_> {
        fn entries(&self, directory: &Path) -> Result<Vec<(PathBuf, Entry)>, String> {
            match directory.to_str().unwrap() {
                "repo" => Ok(vec![
                    (directory.join("Tools"), Entry::directory),
                    (directory.join(".git"), Entry::directory),
                ]),
                "repo/Tools" => Ok(vec![
                    (directory.join("Policy"), Entry::directory),
                    (directory.join("RustSyntax"), Entry::directory),
                ]),
                "repo/Tools/RustSyntax" => Ok(vec![
                    (directory.join("target"), Entry::directory),
                    (directory.join("Cargo.toml"), Entry::file),
                ]),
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
    fn discoveryReportsFailuresAndSkipsGeneratedFiles() {
        for (input, expected) in [
            ("fn main() {}", (0, "Policy passed")),
            ("link", (1, "unsupported link Tools/Policy/src/main.rs")),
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

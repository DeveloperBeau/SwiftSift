//! The executable uses both real file adapters over one in-memory directory.
use LocalFiles::{FileAccessing, FileMetadata, FileWriter};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

const Source: &str = "A Folder/é.swift";
const Temporary: &str = "A Folder/.sift-0.tmp";

const Profile: &str = "Settings.toml";
const Settings: &str = "schema=1\n[lint.settings]\nforceTry='warning'\ntrailingNewline='error'";

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Entry {
    source,
    stage,
    profile,
}

struct Directory {
    profiles: Cell<usize>,
    sourceReads: Cell<usize>,
    source: RefCell<Vec<u8>>,
    stage: RefCell<Option<Vec<u8>>>,
    writes: Cell<usize>,
    copies: Cell<usize>,
    failure: Option<&'static str>,
}

impl Directory {
    fn new(contents: &[u8], failure: Option<&'static str>) -> Self {
        Self {
            profiles: Cell::new(0),
            sourceReads: Cell::new(0),
            source: RefCell::new(contents.to_vec()),
            stage: RefCell::new(None),
            writes: Cell::new(0),
            copies: Cell::new(0),
            failure,
        }
    }

    fn profile(&self) -> &'static [u8] {
        if self.failure == Some("encoding") {
            b"schema=1\n# \xff"
        } else {
            Settings.as_bytes()
        }
    }

    fn invoke(&self, command: &str) -> (u8, String, String) {
        let mut output = vec![];
        let mut diagnostics = vec![];
        let arguments = [
            OsString::from("not-the-command"),
            command.into(),
            Source.into(),
        ];
        let status = super::runWithWriter(
            arguments,
            self,
            &FileWriter::new(self),
            &mut output,
            &mut diagnostics,
        );
        (
            status,
            String::from_utf8(output).unwrap(),
            String::from_utf8(diagnostics).unwrap(),
        )
    }
}

impl FileAccessing for Directory {
    type Handle = Entry;

    fn entry(&self, path: &Path) -> Result<FileMetadata, String> {
        if path == Path::new(Profile) || path == Path::new("settings.toml") {
            if self.failure == Some("alias") && self.stage.borrow().is_some() {
                return self.metadata(&Entry::source);
            }
            return self.metadata(&Entry::profile);
        }
        assert!(path == Path::new(Source) || path == Path::new(Temporary));
        self.metadata(if path == Path::new(Temporary) {
            &Entry::stage
        } else {
            &Entry::source
        })
    }

    fn metadata(&self, entry: &Entry) -> Result<FileMetadata, String> {
        let (number, length) = match entry {
            Entry::stage => (2, self.stage.borrow().as_ref().unwrap().len()),
            Entry::source => (1, self.source.borrow().len()),
            Entry::profile => (3, self.profile().len()),
        };
        Ok(FileMetadata {
            device: 1,
            number,
            links: 1,
            owner: 1,
            group: 1,
            mode: 0o600,
            length: length as u64,
            modified: (0, 0),
            changed: (0, 0),
            isRegular: true,
        })
    }

    fn open(&self, path: &Path, willReplace: bool) -> Result<Entry, String> {
        if path == Path::new(Profile) || path == Path::new("settings.toml") {
            assert!(!willReplace);
            if self.failure == Some("unreadable") {
                return Err("Cannot read profile".into());
            }
            self.profiles.set(self.profiles.get() + 1);
            return Ok(Entry::profile);
        }
        assert_eq!(path, Path::new(Source));
        if willReplace {
            self.writes.set(self.writes.get() + 1);
            if self.failure == Some("concurrent") {
                self.source.replace(b"let x=2".to_vec());
            }
        }
        if !willReplace {
            self.sourceReads.set(self.sourceReads.get() + 1);
        }
        Ok(Entry::source)
    }

    fn lock(&self, entry: &Entry) -> Result<(), String> {
        assert_ne!(*entry, Entry::profile);
        Ok(())
    }

    fn bytes(&self, entry: &mut Entry, limit: u64) -> Result<Vec<u8>, String> {
        let data = match entry {
            Entry::stage => self.stage.borrow().clone().unwrap(),
            Entry::source => self.source.borrow().clone(),
            Entry::profile => self.profile().to_vec(),
        };
        assert_eq!(limit, data.len() as u64 + 1);
        Ok(data)
    }

    fn create(&self, path: &Path) -> Result<Option<Entry>, String> {
        assert_eq!(path, Path::new(Temporary));
        assert!(self.stage.replace(Some(vec![])).is_none());
        Ok(Some(Entry::stage))
    }

    fn write(&self, entry: &mut Entry, source: &str) -> Result<(), String> {
        assert_eq!(*entry, Entry::stage);
        self.copies.set(self.copies.get() + 1);
        self.stage
            .borrow_mut()
            .as_mut()
            .unwrap()
            .extend_from_slice(source.as_bytes());
        Ok(())
    }

    fn setMode(&self, entry: &Entry, mode: u32) -> Result<(), String> {
        assert_eq!(*entry, Entry::stage);
        assert_eq!(mode, 0o600);
        Ok(())
    }

    fn synchronize(&self, entry: &Entry) -> Result<(), String> {
        assert_eq!(*entry, Entry::stage);
        Ok(())
    }

    fn publish(&self, temporary: &Path, target: &Path) -> Result<(), String> {
        assert_eq!(
            (temporary, target),
            (Path::new(Temporary), Path::new(Source))
        );
        if self.failure == Some("rename") {
            return Err("Cannot rename".into());
        }
        self.source.replace(self.stage.take().unwrap());
        Ok(())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        assert_eq!(path, Path::new(Temporary));
        assert!(self.stage.take().is_some());
        Ok(())
    }
}

#[test]
fn executableArgumentsReachAReadOnlyCheckThenOneVerifiedReplacement() {
    let source = b"\xef\xbb\xbflet x=1\r\n";
    let files = Directory::new(source, None);
    let warning = "A Folder/é.swift:1:9: warning: Use one space on each side of the assignment sign. [assignmentSpacing]\n";
    assert_eq!(files.invoke("check"), (1, String::new(), warning.into()));
    assert_eq!(*files.source.borrow(), source);
    assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
    for mode in ["fix", "fix", "check"] {
        assert_eq!(files.invoke(mode), (0, String::new(), String::new()));
        assert_eq!(*files.source.borrow(), b"\xef\xbb\xbflet x = 1\r\n");
        assert_eq!((files.writes.get(), files.copies.get()), (1, 1));
        assert!(files.stage.borrow().is_none());
    }
}

#[test]
fn failedPublicationLeavesNoStagingFileAndPreservesCurrentSource() {
    for (failure, reason, contents, copies) in [
        ("concurrent", "File contents changed", "let x=2", 0),
        ("rename", "Cannot rename", "let x=1", 1),
    ] {
        let files = Directory::new(b"let x=1", Some(failure));
        assert_eq!(
            files.invoke("fix"),
            (
                2,
                String::new(),
                format!("A Folder/é.swift: error: {reason}\n")
            )
        );
        assert_eq!(*files.source.borrow(), contents.as_bytes());
        assert_eq!((files.writes.get(), files.copies.get()), (1, copies));
        assert!(files.stage.borrow().is_none());
    }
}

#[test]
fn malformedFileBytesAlwaysFailBeforeWriting() {
    for byte in 128..=255 {
        let data = [b'/', b'/', byte];
        let files = Directory::new(&data, None);
        for mode in ["check", "fix"] {
            assert_eq!(
                files.invoke(mode),
                (
                    2,
                    String::new(),
                    "A Folder/é.swift: error: Source is not UTF-8\n".into()
                )
            );
            assert_eq!(*files.source.borrow(), data);
            assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
            assert!(files.stage.borrow().is_none());
        }
    }
}

#[test]
fn selectedCommandsReachTheGuardedWriterOnceAndPreserveTheMark() {
    let input = b"\xef\xbb\xbflet x=1\r\n\r\n";
    let output = b"\xef\xbb\xbflet x=1\r\n";
    for failure in [None, Some("concurrent"), Some("rename")] {
        let files = Directory::new(input, failure);
        let invoke = |mode: &str| {
            let mut out = vec![];
            let mut err = vec![];
            let args =
                ["sift", mode, "--rule", "lint/trailingNewline", "--", Source].map(OsString::from);
            let code =
                super::runWithWriter(args, &files, &FileWriter::new(&files), &mut out, &mut err);
            (
                code,
                String::from_utf8(out).unwrap(),
                String::from_utf8(err).unwrap(),
            )
        };
        let warning = "A Folder/é.swift:2:1: warning: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n";
        assert_eq!(invoke("check"), (0, warning.into(), String::new()));
        assert_eq!(*files.source.borrow(), input);
        assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
        if let Some(problem) = failure {
            let concurrent = problem == "concurrent";
            let reason = if concurrent {
                "Source changed while opening"
            } else {
                "Cannot rename"
            };
            assert_eq!(
                invoke("fix"),
                (
                    2,
                    String::new(),
                    format!("A Folder/é.swift: error: {reason}\n")
                )
            );
            let expected: &[u8] = if concurrent { b"let x=2" } else { input };
            assert_eq!(*files.source.borrow(), expected);
            assert_eq!(
                (files.writes.get(), files.copies.get()),
                (1, usize::from(!concurrent))
            );
        } else {
            for mode in ["fix", "fix", "check"] {
                assert_eq!(invoke(mode), (0, String::new(), String::new()));
                assert_eq!(*files.source.borrow(), output);
                assert_eq!((files.writes.get(), files.copies.get()), (1, 1));
            }
        }
        assert!(files.stage.borrow().is_none());
    }
}

#[test]
fn trailingJSONUsesSeparateCRAndLFLinesWithoutMovingTheWrite() {
    let original = "\u{feff}// 💡\r\nlet π = 2\r\n\r\n";
    let files = Directory::new(original.as_bytes(), None);
    let check = |expected: &str| {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let args = [
            "sift",
            "check",
            "--rule",
            "lint/trailingNewline",
            "--reporter",
            "json",
            "--",
            Source,
        ]
        .map(OsString::from);
        assert_eq!(
            super::runWithWriter(args, &files, &FileWriter::new(&files), &mut out, &mut err),
            0
        );
        assert_eq!(String::from_utf8(out).unwrap(), expected);
        assert!(err.is_empty());
        assert!(files.stage.borrow().is_none());
    };
    check(concat!(
        r#"[{"file":"A Folder/é.swift","line":6,"reason":"Files should have a single trailing newline","rule_id":"trailing_newline","character":null,"severity":"Warning","type":"Trailing Newline"}]"#,
        "\n"
    ));
    assert_eq!(*files.source.borrow(), original.as_bytes());
    assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
    for _ in 0..2 {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let args = [
            "sift",
            "fix",
            "--rule",
            "lint/trailingNewline",
            "--",
            Source,
        ]
        .map(OsString::from);
        assert_eq!(
            super::runWithWriter(args, &files, &FileWriter::new(&files), &mut out, &mut err),
            0
        );
        assert!(out.is_empty() && err.is_empty());
        check("[]\n");
        assert_eq!(
            *files.source.borrow(),
            "\u{feff}// 💡\r\nlet π = 2\r\n".as_bytes()
        );
        assert_eq!((files.writes.get(), files.copies.get()), (1, 1));
    }
}

#[test]
fn nativeProfileCrossesBothAdaptersWithoutBecomingAReplacement() {
    for failure in [None, Some("alias"), None] {
        let files = Directory::new(b"try! f()", failure);
        let run = |mode: &str, rule: &str, input: &str| {
            let mut out = Vec::new();
            let mut err = Vec::new();
            let args = [
                "sift", mode, "--rule", rule, "--config", Profile, "--", input,
            ]
            .map(OsString::from);
            let code =
                super::runWithWriter(args, &files, &FileWriter::new(&files), &mut out, &mut err);
            (
                code,
                String::from_utf8(out).unwrap(),
                String::from_utf8(err).unwrap(),
            )
        };
        for mode in ["check", "fix"] {
            assert_eq!(
                run(mode, "lint/trailingNewline", "settings.toml"),
                (
                    2,
                    String::new(),
                    "settings.toml: error: The source and protected file are the same\n".into()
                )
            );
        }
        assert_eq!(files.profiles.get(), 2);
        assert_eq!(files.sourceReads.get(), 0);
        assert_eq!(
            run("check", "lint/forceTry", Source),
            (
                0,
                "A Folder/é.swift:1:1: warning: Force Try Violation: Force tries should be avoided (force_try)\n".into(),
                String::new()
            )
        );
        assert_eq!(
            run("check", "lint/trailingNewline", Source),
            (
                2,
                "A Folder/é.swift:1:1: error: Trailing Newline Violation: Files should have a single trailing newline (trailing_newline)\n".into(),
                String::new()
            )
        );
        assert_eq!(*files.source.borrow(), b"try! f()");
        assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
        let result = run("fix", "lint/trailingNewline", Source);
        if failure.is_some() {
            assert_eq!(
                result,
                (
                    2,
                    String::new(),
                    "A Folder/é.swift: error: The source and protected file are the same\n".into()
                )
            );
            assert_eq!(*files.source.borrow(), b"try! f()");
            assert_eq!(files.profiles.get(), 5);
            assert_eq!(files.sourceReads.get(), 3);
        } else {
            assert_eq!(result, (0, String::new(), String::new()));
            assert_eq!(
                run("fix", "lint/trailingNewline", Source),
                (0, String::new(), String::new())
            );
            assert_eq!(
                run("check", "lint/trailingNewline", Source),
                (0, String::new(), String::new())
            );
            assert_eq!(*files.source.borrow(), b"try! f()\n");
            assert_eq!(files.profiles.get(), 7);
            assert_eq!(files.sourceReads.get(), 5);
        }
        assert_eq!((files.writes.get(), files.copies.get()), (1, 1));
        assert!(files.stage.borrow().is_none());
    }
}

#[test]
fn anUnreadableProfileCannotStartASourceRead() {
    for (failure, message, opened) in [
        ("encoding", "Settings.toml: error: Source is not UTF-8\n", 1),
        (
            "unreadable",
            "Settings.toml: error: Cannot read profile\n",
            0,
        ),
    ] {
        for command in ["fix", "check"] {
            let files = Directory::new(b"value", Some(failure));
            let args = [
                "sift",
                command,
                "--config",
                Profile,
                "--rule",
                "lint/trailingNewline",
                "--",
                Source,
            ]
            .map(OsString::from);
            let mut out = Vec::new();
            let mut err = Vec::new();
            assert_eq!(
                super::runWithWriter(args, &files, &FileWriter::new(&files), &mut out, &mut err),
                2
            );
            assert!(out.is_empty());
            assert_eq!(err, message.as_bytes());
            assert_eq!(files.profiles.get(), opened);
            assert_eq!(files.sourceReads.get(), 0);
            assert_eq!((files.writes.get(), files.copies.get()), (0, 0));
            assert_eq!(*files.source.borrow(), b"value");
            assert!(files.stage.borrow().is_none());
        }
    }
}

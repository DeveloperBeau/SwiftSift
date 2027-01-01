//! Whole-command tests with independent in-memory files, identities and synchronization events.
use Domain::{RevisedSource, Revising, SourceWriting};
use Entities::{Finding, Revision, Span};
use LocalFiles::{FileAccessing, FileMetadata, FileReader, FileWriter};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Item {
    metadata: FileMetadata,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct State {
    items: BTreeMap<String, Item>,
    aliases: BTreeMap<String, String>,
    events: Vec<String>,
    numbered: u64,
    faults: BTreeSet<String>,
    detached: BTreeMap<u64, Item>,
    flushes: Vec<Vec<String>>,
    completed: BTreeSet<String>,
    live: usize,
    peak: usize,
    locked: BTreeSet<u64>,
}

impl State {
    fn put(&mut self, path: &str, bytes: &[u8], mode: u32, device: u64) -> u64 {
        self.numbered += 1;
        self.items.insert(
            path.into(),
            Item {
                metadata: FileMetadata {
                    device,
                    number: self.numbered,
                    links: 1,
                    owner: 7,
                    group: 19,
                    mode,
                    length: bytes.len() as u64,
                    modified: (1, 2),
                    changed: (1, 3),
                    isRegular: true,
                },
                bytes: bytes.to_vec(),
            },
        );
        self.numbered
    }

    fn swap(&mut self, path: &str) {
        let previous = self.items.remove(path).unwrap();
        self.put(path, b"foreign", 0o600, previous.metadata.device);
        self.detached.insert(previous.metadata.number, previous);
    }

    fn opened(&self, file: &Handle) -> Result<&Item, String> {
        if let Some(item) = self.detached.get(&file.number) {
            return Ok(item);
        }
        self.item(&file.path)
    }

    fn resolve(&self, path: &Path) -> String {
        let name = path.to_str().unwrap();
        self.aliases
            .get(name)
            .map_or(name, String::as_str)
            .to_owned()
    }

    fn item(&self, name: &str) -> Result<&Item, String> {
        self.items.get(name).ok_or_else(|| "Missing".into())
    }
}

struct Handle {
    path: String,
    number: u64,
    isLocked: Cell<bool>,
    state: Arc<Mutex<State>>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        state.live -= 1;
        if self.isLocked.get() {
            state.locked.remove(&self.number);
        }
    }
}

struct Volume {
    capacity: usize,
    state: Arc<Mutex<State>>,
}

impl Volume {
    fn new(files: &[(&str, &str)], faults: &[&str]) -> Self {
        let mut state = State::default();
        for (path, content) in files {
            state.put(path, content.as_bytes(), 0o640, 1);
        }
        state.faults.extend(faults.iter().map(|s| s.to_string()));
        Self {
            capacity: usize::MAX,
            state: Arc::new(Mutex::new(state)),
        }
    }

    fn handle(&self, state: &mut State, path: String, number: u64) -> Handle {
        state.live += 1;
        state.peak = state.peak.max(state.live);
        Handle {
            path,
            number,
            isLocked: Cell::new(false),
            state: Arc::clone(&self.state),
        }
    }

    fn contents(&self, path: &str) -> String {
        let state = self.state.lock().unwrap();
        String::from_utf8(state.items[path].bytes.clone()).unwrap()
    }

    fn events(&self, prefix: &str) -> Vec<String> {
        self.state
            .lock()
            .unwrap()
            .events
            .iter()
            .filter(|event| event.starts_with(prefix))
            .cloned()
            .collect()
    }

    fn flushSizes(&self) -> Vec<usize> {
        self.state
            .lock()
            .unwrap()
            .flushes
            .iter()
            .map(Vec::len)
            .collect()
    }

    fn assertReleased(&self) {
        let state = self.state.lock().unwrap();
        assert_eq!(state.live, 0);
        assert!(state.locked.is_empty());
        assert!(state.completed.is_empty());
        assert!(
            state.items.keys().all(|name| !name.contains(".sift-")),
            "{:?}",
            state.items.keys()
        );
    }

    fn runWith(&self, args: &[&str], errors: &mut dyn Write) -> (u8, String) {
        let mut output = vec![];
        let result = super::run(
            std::iter::once(OsString::from("sift")).chain(args.iter().map(OsString::from)),
            self,
            &mut output,
            errors,
        );
        (result, String::from_utf8(output).unwrap())
    }

    fn run(&self, args: &[&str]) -> (u8, String) {
        let mut errors = vec![];
        let (status, output) = self.runWith(args, &mut errors);
        assert!(output.is_empty());
        (status, String::from_utf8(errors).unwrap())
    }
}

impl FileAccessing for Volume {
    type Handle = Handle;

    fn entry(&self, path: &Path) -> Result<FileMetadata, String> {
        let mut state = self.state.lock().unwrap();
        let name = state.resolve(path);
        state.events.push(format!("entry {name}"));
        Ok(state.item(&name)?.metadata)
    }

    fn metadata(&self, file: &Handle) -> Result<FileMetadata, String> {
        let state = self.state.lock().unwrap();
        Ok(state.opened(file)?.metadata)
    }

    fn open(&self, path: &Path, willReplace: bool) -> Result<Handle, String> {
        let mut state = self.state.lock().unwrap();
        let name = state.resolve(path);
        if willReplace && state.faults.contains(&format!("drift {name}")) {
            state.items.get_mut(&name).unwrap().metadata.changed = (2, 4);
        }
        let number = state.item(&name)?.metadata.number;
        state.events.push(format!("open {name} {willReplace}"));
        Ok(self.handle(&mut state, name, number))
    }

    fn lock(&self, file: &Handle) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        state.events.push(format!("lock {}", file.path));
        if state.faults.contains(&format!("busy {}", file.path))
            || !state.locked.insert(file.number)
        {
            return Err("Busy".into());
        }
        if state.faults.contains(&format!("replace {}", file.path)) {
            state.swap(&file.path);
        }
        file.isLocked.set(true);
        Ok(())
    }

    fn bytes(&self, file: &mut Handle, limit: u64) -> Result<Vec<u8>, String> {
        let mut state = self.state.lock().unwrap();
        state.events.push(format!("read {}", file.path));
        let source = &state.opened(file)?.bytes;
        Ok(source[..source.len().min(limit as usize)].to_vec())
    }

    fn create(&self, path: &Path) -> Result<Option<Handle>, String> {
        let mut state = self.state.lock().unwrap();
        let name = state.resolve(path);
        state.events.push(format!("create {name}"));
        if state.items.contains_key(&name) {
            return Ok(None);
        }
        let device = if state.faults.contains("stage device") {
            2
        } else if name.starts_with("Other/") {
            9
        } else {
            1
        };
        let number = state.put(&name, b"", 0o600, device);
        Ok(Some(self.handle(&mut state, name, number)))
    }

    fn write(&self, file: &mut Handle, source: &str) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        state.events.push(format!("write {}", file.path));
        if state.faults.contains(&format!("fail {}", file.path)) {
            return Err("Disk full".into());
        }
        if !file.isLocked.get() || state.items[&file.path].metadata.number != file.number {
            return Err("Unowned write".into());
        }
        let item = state.items.get_mut(&file.path).unwrap();
        item.bytes = source.as_bytes().to_vec();
        item.metadata.length = source.len() as u64;
        Ok(())
    }

    fn setMode(&self, file: &Handle, mode: u32) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        state.events.push(format!("mode {} {mode:o}", file.path));
        state.items.get_mut(&file.path).unwrap().metadata.mode = mode;
        Ok(())
    }

    fn groupCapacity(&self, fileCount: usize) -> usize {
        self.state
            .lock()
            .unwrap()
            .events
            .push(format!("capacity {fileCount}"));
        self.capacity
    }

    fn synchronizeForGroup(&self, file: &Handle, source: &str) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let item = state.item(&file.path)?;
        if item.bytes != source.as_bytes() || item.metadata.mode != 0o640 {
            return Err("Incorrect synchronized bytes or mode".into());
        }
        state.events.push(format!("complete {}", file.path));
        if state.faults.contains(&format!("incomplete {}", file.path)) {
            return Err("Incomplete write".into());
        }
        state.completed.insert(file.path.clone());
        Ok(())
    }

    fn synchronize(&self, file: &Handle) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let device = state.item(&file.path)?.metadata.device;
        state.events.push(format!("flush {device} {}", file.path));
        let completed = std::mem::take(&mut state.completed).into_iter().collect();
        state.flushes.push(completed);
        if state.faults.contains("flush") {
            return Err("Flush failed".into());
        }
        if state.faults.contains("stale") {
            state.items.get_mut("B").unwrap().bytes = b"let b=9".to_vec();
        }
        if state.faults.contains("alias") {
            let number = state.items["B"].metadata.number;
            state.items.get_mut("Style").unwrap().metadata.number = number;
        }
        if state.faults.contains("swap") {
            state.swap(".sift-1-0.tmp");
        }
        if state.faults.contains("mode") {
            state.items.get_mut(".sift-1-0.tmp").unwrap().metadata.mode = 0o666;
        }
        if state.faults.contains("profile type") {
            state.items.get_mut("Style").unwrap().metadata.isRegular = false;
        }
        if state.faults.contains("tamper") {
            state.items.get_mut(".sift-1-0.tmp").unwrap().bytes = b"let b = 9".to_vec();
        }
        Ok(())
    }

    fn publish(&self, temporary: &Path, target: &Path) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let source = state.resolve(temporary);
        let name = state.resolve(target);
        state.events.push(format!("publish {name}"));
        for path in [&source, &name] {
            if !state.locked.contains(&state.items[path].metadata.number) {
                return Err("Published without lock".into());
            }
        }
        if state.faults.contains(&format!("rename {name}")) {
            return Err("Rename failed".into());
        }
        let item = state.items.remove(&source).unwrap();
        state.items.insert(name, item);
        Ok(())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let name = state.resolve(path);
        state.events.push(format!("remove {name}"));
        if state.faults.contains(&format!("cleanup {name}")) {
            return Err("Removal failed".into());
        }
        state.items.remove(&name).ok_or("Already removed")?;
        Ok(())
    }
}

const Trio: [(&str, &str); 3] = [("A", "let a=1"), ("B", "let b=2"), ("C", "let c=3")];

#[test]
fn groupedChangesFlushOnceBeforePublishingInArgumentOrderAndRepeatWithoutWriting() {
    let disk = Volume::new(
        &[
            ("Z", "let z=9"),
            ("Unchanged", "let y = 7"),
            ("A", "let a=1"),
            ("App Tests/π.swift", "let π=3\r\n"),
        ],
        &[],
    );
    let args = ["fix", "Z", "Unchanged", "Z", "App Tests/π.swift", "A", "A"];
    assert_eq!(disk.run(&args), (0, String::new()));
    disk.assertReleased();
    assert_eq!(disk.contents("Z"), "let z = 9");
    assert_eq!(disk.contents("Unchanged"), "let y = 7");
    assert_eq!(disk.contents("App Tests/π.swift"), "let π = 3\r\n");
    assert_eq!(disk.contents("A"), "let a = 1");
    assert_eq!(disk.events("open Unchanged"), ["open Unchanged false"]);
    assert_eq!(disk.events("open Z"), ["open Z false", "open Z true"]);
    assert_eq!(disk.events("open A "), ["open A false", "open A true"]);
    assert_eq!(disk.events("flush"), ["flush 1 .sift-2-0.tmp"]);
    let events = disk.events("");
    let before = |prefix: &str| {
        events
            .iter()
            .position(|event| event.starts_with(prefix))
            .unwrap()
    };
    for name in [".sift-0.tmp", "App Tests/.sift-1-0.tmp", ".sift-2-0.tmp"] {
        assert!(before(&format!("complete {name}")) < before("flush"));
    }
    assert!(before("flush") < before("publish"));
    assert_eq!(disk.flushSizes(), [3]);
    assert_eq!(disk.state.lock().unwrap().peak, 6);
    assert_eq!(disk.run(&args), (0, String::new()));
    assert_eq!(
        disk.events("publish"),
        ["publish Z", "publish App Tests/π.swift", "publish A"]
    );
    assert_eq!(disk.events("write").len(), 3);
    assert_eq!(disk.events("remove").len(), 0);
    assert_eq!(disk.flushSizes(), [3]);
    disk.assertReleased();
}

#[test]
fn generatedWorkspacesBoundOpenHandlesAndPublishEachDistinctInputExactlyOnce() {
    for (count, sizes) in [
        (1, vec![0]),
        (4, vec![4]),
        (5, vec![5]),
        (8, vec![8]),
        (63, vec![63]),
        (64, vec![64]),
        (65, vec![65]),
        (128, vec![128]),
        (255, vec![255]),
        (256, vec![256]),
        (257, vec![256, 1]),
        (512, vec![256, 256]),
        (1025, vec![256, 256, 256, 256, 1]),
        (2, vec![2]),
    ] {
        let disk = Volume::new(&[], &[]);
        let mut paths = vec![];
        for i in 0..count {
            let path = format!("Package {}/Sources/Target {}/Item {i}.swift", i % 5, i % 3);
            disk.state
                .lock()
                .unwrap()
                .put(&path, format!("let n={i}\n").as_bytes(), 0o640, 1);
            paths.push(path);
        }
        let mut args = vec!["fix", "--"];
        args.extend(paths.iter().map(String::as_str));
        args.push(&paths[0]);
        assert_eq!(disk.run(&args), (0, String::new()));
        assert_eq!(disk.flushSizes(), sizes, "count {count}");
        assert_eq!(disk.state.lock().unwrap().peak, 2 * count.min(256));
        assert_eq!(
            disk.events("publish"),
            paths
                .iter()
                .map(|p| format!("publish {p}"))
                .collect::<Vec<_>>()
        );
        let requests = disk.events("capacity");
        if count == 1 {
            assert!(requests.is_empty());
        } else {
            assert_eq!(requests, [format!("capacity {}", count.min(256))]);
        }
        assert_eq!(disk.events("create").len(), count);
        assert_eq!(disk.events("write").len(), count);
        assert_eq!(
            disk.events("complete").len(),
            if count == 1 { 0 } else { count }
        );
        for (index, path) in paths.iter().enumerate() {
            assert_eq!(disk.contents(path), format!("let n = {index}\n"));
        }
        disk.assertReleased();
    }
}

#[test]
fn aDeviceChangeOrAnotherSpellingEndsTheGroupBeforeReadingTheNextSource() {
    let disk = Volume::new(
        &[
            ("A", "let a=1"),
            ("B", "let b=2"),
            ("Other/C", "let c=3"),
            ("D", "let d=4"),
        ],
        &[],
    );
    {
        let mut state = disk.state.lock().unwrap();
        state.aliases.insert("./A".into(), "A".into());
        state.items.get_mut("Other/C").unwrap().metadata.device = 9;
    }
    assert_eq!(
        disk.run(&["fix", "A", "B", "./A", "Other/C", "D"]),
        (0, String::new())
    );
    assert_eq!(
        disk.events("publish"),
        ["publish A", "publish B", "publish Other/C", "publish D"]
    );
    assert_eq!(
        disk.events("flush"),
        [
            "flush 1 .sift-1-0.tmp",
            "flush 9 Other/.sift-0.tmp",
            "flush 1 .sift-0.tmp"
        ]
    );
    assert_eq!(disk.flushSizes(), [2, 1, 1]);
    let events = disk.events("");
    let last = |needle: &str| events.iter().rposition(|e| e == needle).unwrap();
    assert!(last("publish B") < last("open A false"));
    assert!(last("publish Other/C") < last("open D false"));
    assert_eq!(disk.contents("A"), "let a = 1");
    assert_eq!(disk.contents("Other/C"), "let c = 3");
    disk.assertReleased();
}

#[test]
fn serialAndUnsupportedWritersNeverRelyOnAnotherFilesFlush() {
    let mut disk = Volume::new(&Trio, &[]);
    assert!(FileWriter::new(&disk).startGroup(3, None).is_none());
    disk.capacity = 0;
    assert!(
        FileWriter::forWorkspace(&disk)
            .startGroup(3, None)
            .is_none()
    );
    assert_eq!(disk.run(&["fix", "A", "B", "C"]), (0, String::new()));
    assert_eq!(disk.events("complete").len(), 0);
    assert_eq!(
        disk.events("publish"),
        ["publish A", "publish B", "publish C"]
    );
    assert_eq!(disk.flushSizes(), [0, 0, 0]);
    assert_eq!(disk.state.lock().unwrap().peak, 2);
    disk.assertReleased();
}

#[test]
fn oneBadStageReportsItsOwnPathAndDoesNotCancelIndependentFiles() {
    for (fault, reason, contents, size) in [
        ("busy B", "Busy", "let b=2", 2),
        ("busy .sift-1-0.tmp", "Busy", "let b=2", 2),
        ("fail .sift-1-0.tmp", "Disk full", "let b=2", 2),
        ("incomplete .sift-1-0.tmp", "Incomplete write", "let b=2", 2),
        ("drift B", "Source changed while opening", "let b=2", 2),
        ("stale", "File contents changed", "let b=9", 3),
        (
            "mode",
            "Cannot preserve file ownership or permissions",
            "let b=2",
            3,
        ),
        ("tamper", "File contents changed", "let b=2", 3),
        ("rename B", "Rename failed", "let b=2", 3),
        ("busy B", "Busy", "let b=2", 2),
    ] {
        let disk = Volume::new(&Trio, &[fault]);
        assert_eq!(
            disk.run(&["fix", "A", "B", "C"]),
            (2, format!("B: error: {reason}\n")),
            "{fault}"
        );
        assert_eq!(disk.contents("A"), "let a = 1");
        assert_eq!(disk.contents("B"), contents);
        assert_eq!(disk.contents("C"), "let c = 3");
        assert_eq!(disk.flushSizes(), [size]);
        assert_eq!(
            disk.events("publish B").len(),
            usize::from(fault == "rename B")
        );
        assert_eq!(
            disk.events("remove").len(),
            usize::from(fault != "busy B" && fault != "drift B")
        );
        disk.assertReleased();
    }
}

#[test]
fn failedFlushStopsEveryReadyFileAndPreservesEarlierPreparationErrors() {
    for (fault, errors, removals, sizes) in [
        (
            vec!["flush"],
            "A: error: Flush failed\nB: error: Flush failed\nC: error: Flush failed\n",
            3,
            vec![3],
        ),
        (
            vec!["flush", "busy B"],
            "A: error: Flush failed\nB: error: Busy\nC: error: Flush failed\n",
            2,
            vec![2],
        ),
        (
            vec!["busy A", "busy B", "busy C"],
            "A: error: Busy\nB: error: Busy\nC: error: Busy\n",
            0,
            vec![],
        ),
        (
            vec!["stage device"],
            concat!(
                "A: error: Temporary identity changed during staging\n",
                "B: error: Temporary identity changed during staging\n",
                "C: error: Temporary identity changed during staging\n"
            ),
            3,
            vec![],
        ),
    ] {
        let disk = Volume::new(&Trio, &fault);
        assert_eq!(disk.run(&["fix", "A", "B", "C"]), (2, errors.into()));
        assert_eq!(disk.events("publish").len(), 0);
        assert_eq!(disk.events("remove").len(), removals);
        assert_eq!(disk.flushSizes(), sizes);
        if fault.contains(&"stage device") {
            assert!(disk.events("write").is_empty());
        }
        for (name, original) in Trio {
            assert_eq!(disk.contents(name), original);
        }
        disk.assertReleased();
    }
}

#[test]
fn anUnfamiliarTemporaryIsNeverWrittenOrRemovedAndCleanupFailuresAreReported() {
    for (fault, reason, bytes, hasWrite, attempts) in [
        (
            "swap",
            "File changed while reading. Cleanup failed. Temporary file was replaced",
            "foreign",
            true,
            0,
        ),
        (
            "replace .sift-1-0.tmp",
            "Temporary identity changed during staging. Cleanup failed. Temporary file was replaced",
            "foreign",
            false,
            0,
        ),
        (
            "cleanup .sift-1-0.tmp",
            "Rename failed. Cleanup failed. Removal failed",
            "let b = 2",
            true,
            1,
        ),
    ] {
        let disk = Volume::new(&Trio, &[fault, "rename B"]);
        assert_eq!(
            disk.run(&["fix", "A", "B", "C"]),
            (2, format!("B: error: {reason}\n"))
        );
        assert_eq!(disk.contents(".sift-1-0.tmp"), bytes);
        assert_eq!(disk.contents("B"), "let b=2");
        assert_eq!(disk.contents("C"), "let c = 3");
        assert_eq!(disk.events("remove").len(), attempts);
        assert_eq!(
            disk.events("write .sift-1-0.tmp").len(),
            usize::from(hasWrite)
        );
        let state = disk.state.lock().unwrap();
        assert_eq!(state.live, 0);
        assert!(state.locked.is_empty());
    }
}

#[test]
fn aClosedDiagnosticStreamAbandonsLaterStagesAndAllTheirLocks() {
    struct Closed(bool, Vec<u8>);
    impl Write for Closed {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.0 {
                return Err(std::io::Error::other("Closed"));
            }
            self.1.extend(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("Not flushed"))
        }
    }
    for writeFails in [true, false, true] {
        for fault in ["busy B", "rename B"] {
            let disk = Volume::new(&Trio, &[fault]);
            let mut errors = Closed(writeFails, vec![]);
            assert_eq!(
                disk.runWith(&["fix", "A", "B", "C"], &mut errors),
                (2, String::new())
            );
            let expected = match (writeFails, fault) {
                (true, _) => "",
                (_, "busy B") => "B: error: Busy\n",
                _ => "B: error: Rename failed\n",
            };
            assert_eq!(errors.1, expected.as_bytes());
            assert_eq!(disk.contents("A"), "let a = 1");
            assert_eq!(disk.contents("B"), "let b=2");
            assert_eq!(disk.contents("C"), "let c=3");
            assert_eq!(disk.events("remove .sift-2-0.tmp").len(), 1);
            assert!(disk.events("publish C").is_empty());
            disk.assertReleased();
        }
        let disk = Volume::new(
            &[
                ("A", "let a=1"),
                ("B", "import Swift\nimport Swift\n"),
                ("C", "let c=3"),
            ],
            &[],
        );
        assert_eq!(
            disk.runWith(&["fix", "A", "B", "C"], &mut Closed(writeFails, vec![])),
            (2, String::new())
        );
        assert_eq!(disk.contents("A"), "let a = 1");
        assert!(disk.events("open C").is_empty());
        disk.assertReleased();
    }
}

#[test]
fn reportedFindingsAndInvalidSourcesKeepTheirPositionsBetweenSuccessfulGroups() {
    let disk = Volume::new(
        &[
            ("A", "let a=1"),
            ("B", "import Swift\nimport Swift\nlet b=2"),
            ("C", "let c=3"),
            ("Folder", "let f=6"),
            ("Broken", "let x=1\n/*"),
            ("E", "let e=5"),
        ],
        &["rename C"],
    );
    disk.state
        .lock()
        .unwrap()
        .items
        .get_mut("Folder")
        .unwrap()
        .metadata
        .isRegular = false;
    let result = disk.run(&["fix", "A", "B", "C", "Broken", "Missing", "Folder", "E"]);
    let report = concat!(
        "B:2:8: warning: Module 'Swift' was already imported in this block. [duplicateImports]\n",
        "C: error: Rename failed\n",
        "Broken:2:1: error: Unterminated block comment at byte 8\n",
        "Missing: error: Missing\n",
        "Folder: error: Expected a regular source file\n"
    );
    assert_eq!(result, (2, report.into()));
    assert_eq!(disk.contents("A"), "let a = 1");
    assert_eq!(disk.contents("B"), "import Swift\nimport Swift\nlet b = 2");
    assert_eq!(disk.contents("C"), "let c=3");
    assert_eq!(disk.contents("E"), "let e = 5");
    assert_eq!(
        disk.events("publish"),
        ["publish A", "publish B", "publish C", "publish E"]
    );
    assert_eq!(disk.flushSizes(), [1, 0, 1, 1]);
    disk.assertReleased();
}

#[test]
fn explicitChecksAndReadOnlyFixesNeverStageBytesButBoundaryFixesCanShareAFlush() {
    let disk = Volume::new(&[("A", "let a = 1\r\n"), ("B", "let b = 2\r")], &[]);
    assert_eq!(
        disk.run(&["check", "--rule", "lint/forceTry", "A", "B"]),
        (0, String::new())
    );
    assert_eq!(
        disk.run(&["fix", "--rule", "lint/forceTry", "A", "B"]),
        (0, String::new())
    );
    assert!(disk.events("create").is_empty());
    assert_eq!(
        disk.events("open"),
        [
            "open A false",
            "open B false",
            "open A false",
            "open B false"
        ]
    );
    assert_eq!(
        disk.run(&["fix", "--rule", "format/linebreaks", "A", "B"]),
        (0, String::new())
    );
    assert_eq!(disk.flushSizes(), [2]);
    assert_eq!(disk.contents("A"), "let a = 1\n");
    assert_eq!(disk.contents("B"), "let b = 2\n");
    disk.assertReleased();
}

#[test]
fn aProtectedProfileIsCheckedAgainForEveryPublication() {
    let files = [("Style", "schema=1\n"), ("A", "let a=1"), ("B", "let b=2")];
    for (fault, status, report, a, b) in [
        ("", 0, "", "let a=1\n", "let b=2\n"),
        (
            "alias",
            2,
            "B: error: The source and protected file are the same\n",
            "let a=1\n",
            "let b=2",
        ),
        (
            "profile type",
            2,
            concat!(
                "A: error: Expected a regular protected file\n",
                "B: error: Expected a regular protected file\n"
            ),
            "let a=1",
            "let b=2",
        ),
        ("", 0, "", "let a=1\n", "let b=2\n"),
    ] {
        let disk = Volume::new(&files, &[fault]);
        assert_eq!(
            disk.run(&[
                "fix",
                "--rule",
                "lint/trailingNewline",
                "--config",
                "Style",
                "A",
                "B"
            ]),
            (status, report.into())
        );
        assert_eq!(disk.contents("Style"), "schema=1\n");
        assert_eq!(disk.contents("A"), a);
        assert_eq!(disk.contents("B"), b);
        assert_eq!(disk.flushSizes(), [2]);
        assert_eq!(disk.events("open Style"), ["open Style false"]);
        disk.assertReleased();
    }
}

struct Output<'a>(&'a str, bool);

impl Revising for Output<'_> {
    fn revision(&self, _: &str) -> Result<Revision, String> {
        let findings = if self.1 {
            vec![Finding {
                ruleID: "manual".into(),
                span: Span::new(self.0, 0, 0).unwrap(),
                message: "Review".into(),
            }]
        } else {
            vec![]
        };
        Ok(Revision {
            source: self.0.into(),
            findings,
        })
    }
}

fn revision(disk: &Volume, name: &str, output: &str) -> RevisedSource {
    RevisedSource::read(name, &FileReader::new(disk), &Output(output, false)).unwrap()
}

#[test]
fn directGroupingRejectsChangedIdentitiesAndFindingsAndResetsAfterFinishing() {
    let disk = Volume::new(&Trio, &[]);
    let writer = FileWriter::forWorkspace(&disk);
    let mut group = writer.startGroup(3, None).unwrap();
    assert!(!group.requiresFlushBefore("Missing"));
    assert_eq!(group.stage(revision(&disk, "A", "let a=1")), Ok(()));
    assert!(!group.requiresFlushBefore("A"));
    let warning = RevisedSource::read("B", &FileReader::new(&disk), &Output("X", true)).unwrap();
    assert_eq!(
        group.stage(warning),
        Err("Report findings before grouping another source".into())
    );
    assert_eq!(group.stage(revision(&disk, "A", "saved")), Ok(()));
    assert!(group.requiresFlushBefore("A"));
    assert!(group.requiresFlushBefore("Missing"));
    assert!(!group.requiresFlushBefore("B"));
    let b = revision(&disk, "B", "ok");
    let c = revision(&disk, "C", "ok");
    {
        let mut state = disk.state.lock().unwrap();
        state.items.get_mut("B").unwrap().metadata.device = 2;
        state.items.get_mut("C").unwrap().metadata.isRegular = false;
    }
    assert!(group.requiresFlushBefore("B"));
    assert!(group.requiresFlushBefore("C"));
    for changed in [revision(&disk, "A", "again"), b, c] {
        assert_eq!(
            group.stage(changed),
            Err("File identity changed before grouping".into())
        );
    }
    disk.state
        .lock()
        .unwrap()
        .items
        .get_mut("A")
        .unwrap()
        .metadata
        .modified = (9, 8);
    let mut failures = vec![];
    group.finish(&mut |p, r| {
        failures.push(format!("{p} {r}"));
        true
    });
    assert_eq!(failures, ["A File identity changed during staging"]);
    assert!(disk.events("create").is_empty());
    assert_eq!(disk.contents("A"), "let a=1");
    assert!(!group.requiresFlushBefore("A"));
    assert_eq!(group.stage(revision(&disk, "A", "new")), Ok(()));
    group.finish(&mut |_, _| panic!("unexpected failure"));
    group.finish(&mut |_, _| panic!("unexpected duplicate"));
    assert_eq!(disk.contents("A"), "new");
    assert_eq!(disk.events("publish"), ["publish A"]);
    assert_eq!(group.stage(revision(&disk, "A", "discard")), Ok(()));
    drop(group);
    assert_eq!(disk.contents("A"), "new");
    assert_eq!(disk.events("create").len(), 1);
    disk.assertReleased();
}

#[test]
fn byteBudgetCountsBothRevisionsAndEachPathAndLetsOneOversizedFileRunAlone() {
    let disk = Volume::new(&[("A", "a"), ("BB", "b"), ("C", "c")], &[]);
    let writer = FileWriter::forWorkspace(&disk);
    let mut group = writer.startGroup(3, None).unwrap();
    let limit = 4_194_304;
    for length in [limit - 7, limit - 6, limit - 5, limit + 1, limit - 7] {
        let text = "x".repeat(length);
        let first = revision(&disk, "A", &text);
        assert!(!group.requiresFlushFor(&first));
        assert_eq!(group.stage(first), Ok(()));
        let second = revision(&disk, "BB", "z");
        assert_eq!(group.requiresFlushBefore("BB"), length >= limit - 2);
        assert_eq!(group.requiresFlushFor(&second), length > limit - 6);
        if length <= limit - 6 {
            assert_eq!(group.stage(second), Ok(()));
            assert_eq!(group.requiresFlushBefore("C"), length == limit - 6);
        } else {
            assert_eq!(group.stage(second), Err("Write group is full".into()));
        }
        group.finish(&mut |_, _| panic!("unexpected failure"));
        assert_eq!(disk.contents("A").len(), length);
        assert_eq!(
            disk.contents("BB"),
            if length <= limit - 6 { "z" } else { "b" }
        );
        let mut state = disk.state.lock().unwrap();
        state.put("A", b"a", 0o640, 1);
        state.put("BB", b"b", 0o640, 1);
    }
    assert_eq!(disk.flushSizes(), [2, 2, 1, 1, 2]);
    disk.assertReleased();
}

#[test]
fn aVerifiedFileThatWouldExceedTheByteLimitStartsTheNextGroup() {
    // Each of the first two paths occupies one byte and the fix adds a newline.
    for (size, expected) in [(1_048_575, vec![2, 1]), (1_048_576, vec![1, 2])] {
        let comment = format!("//{}", "x".repeat(size - 2));
        let disk = Volume::new(&[("A", &comment), ("B", &comment), ("C", "// c")], &[]);
        assert_eq!(
            disk.run(&["fix", "--rule", "lint/trailingNewline", "A", "B", "C"]),
            (0, String::new())
        );
        assert_eq!(disk.flushSizes(), expected);
        for name in ["A", "B"] {
            let output = disk.contents(name);
            assert_eq!(output.len(), size + 1);
            assert_eq!(output.strip_suffix('\n'), Some(comment.as_str()));
        }
        assert_eq!(disk.contents("C"), "// c\n");
        disk.assertReleased();
    }
}

#[test]
fn aFullGroupRejectsAnotherStageWithoutAcquiringLocks() {
    let disk = Volume::new(&[], &[]);
    let writer = FileWriter::forWorkspace(&disk);
    let mut group = writer.startGroup(64, None).unwrap();
    for i in 0..=64 {
        let name = format!("File {i}");
        disk.state.lock().unwrap().put(&name, b"input", 0o640, 1);
        let full = group.requiresFlushBefore(&name);
        assert_eq!(full, i == 64);
        let result = group.stage(revision(&disk, &name, "new"));
        if i == 64 {
            assert_eq!(result, Err("Write group is full".into()));
        } else {
            assert_eq!(result, Ok(()));
        }
    }
    assert!(disk.events("lock").is_empty());
    group.finish(&mut |_, _| panic!("unexpected failure"));
    assert_eq!(disk.contents("File 64"), "input");
    assert_eq!(disk.events("publish").len(), 64);
    assert_eq!(disk.flushSizes(), [64]);
    disk.assertReleased();
}

#[test]
fn aLateProfileAliasStopsPreparationBeforeAnyWrite() {
    let disk = Volume::new(&[("Style", "schema=1"), ("A", "let x=1")], &[]);
    let writer = FileWriter::forWorkspace(&disk);
    let mut group = writer.startGroup(2, Some("Style")).unwrap();
    group.stage(revision(&disk, "A", "let x = 1")).unwrap();
    {
        let mut state = disk.state.lock().unwrap();
        let number = state.items["A"].metadata.number;
        state.items.get_mut("Style").unwrap().metadata.number = number;
    }
    let mut failures = Vec::new();
    group.finish(&mut |path, reason| {
        failures.push(format!("{path}: {reason}"));
        true
    });
    assert_eq!(failures, ["A: The source and protected file are the same"]);
    assert!(disk.events("create").is_empty());
    assert_eq!(disk.contents("Style"), "schema=1");
    assert_eq!(disk.contents("A"), "let x=1");
    disk.assertReleased();
}

#[test]
fn theLastSuccessfulStageFlushesEvenWhenTheTailFails() {
    let disk = Volume::new(&Trio, &["busy C", "fail .sift-1-0.tmp"]);
    assert_eq!(
        disk.run(&["fix", "A", "B", "C"]),
        (2, "B: error: Disk full\nC: error: Busy\n".into())
    );
    assert_eq!(disk.events("flush"), ["flush 1 .sift-0.tmp"]);
    assert_eq!(disk.events("publish"), ["publish A"]);
    assert_eq!(disk.flushSizes(), [1]);
    assert_eq!(disk.contents("A"), "let a = 1");
    assert_eq!(disk.contents("B"), "let b=2");
    assert_eq!(disk.contents("C"), "let c=3");
    disk.assertReleased();
}

#[test]
fn restrictedFileBudgetsSplitWritesOrFallBackToSerialPublication() {
    for (capacity, sizes, peak) in [
        (0, vec![0, 0, 0], 2),
        (1, vec![0, 0, 0], 2),
        (2, vec![2, 1], 4),
        (3, vec![3], 6),
        (128, vec![3], 6),
        (2, vec![2, 1], 4),
    ] {
        let mut disk = Volume::new(&Trio, &[]);
        disk.capacity = capacity;
        assert_eq!(disk.run(&["fix", "A", "B", "C"]), (0, String::new()));
        assert_eq!(disk.flushSizes(), sizes);
        assert_eq!(disk.state.lock().unwrap().peak, peak);
        assert_eq!(disk.events("capacity"), ["capacity 3"]);
        assert_eq!(
            disk.events("publish"),
            ["publish A", "publish B", "publish C"]
        );
        assert_eq!(disk.contents("C"), "let c = 3");
        disk.assertReleased();
    }
}

#[test]
fn onlyMultiFileCorrectionRequestsAnAdapterBudget() {
    let disk = Volume::new(&Trio, &[]);
    for args in [
        vec!["check", "--rule", "lint/forceTry", "A", "B"],
        vec!["fix", "--rule", "lint/forceTry", "A", "B"],
        vec!["fix", "A", "A"],
        vec!["fix", "B"],
    ] {
        assert_eq!(disk.run(&args), (0, String::new()));
        assert!(disk.events("capacity").is_empty());
    }
    assert_eq!(disk.run(&["fix", "B", "C"]), (0, String::new()));
    assert_eq!(disk.events("capacity"), ["capacity 2"]);
    assert_eq!(
        disk.events("publish"),
        ["publish A", "publish B", "publish C"]
    );
    disk.assertReleased();
}

#[test]
fn parallelPreparationKeepsSlotErrorsAndAbandonedStagesInOrder() {
    for count in [5, 9, 22, 63, 64, 7] {
        let disk = Volume::new(&[], &[]);
        let mut paths = Vec::new();
        let mut report = String::new();
        let mut publications = Vec::new();
        let mut changed = Vec::new();
        for i in 0..count {
            let path = format!("Item {i}");
            let mut state = disk.state.lock().unwrap();
            state.put(&path, b"let value=1", 0o640, 1);
            match i % 5 {
                1 => {
                    state.faults.insert(format!("busy {path}"));
                    report.push_str(&format!("{path}: error: Busy\n"));
                }
                3 => {
                    state.faults.insert(format!("incomplete .sift-{i}-0.tmp"));
                    report.push_str(&format!("{path}: error: Incomplete write\n"));
                }
                4 => {
                    state.faults.insert(format!("rename {path}"));
                    report.push_str(&format!("{path}: error: Rename failed\n"));
                    publications.push(format!("publish {path}"));
                }
                _ => {
                    changed.push(path.clone());
                    publications.push(format!("publish {path}"));
                }
            }
            paths.push(path);
        }
        let mut args = vec!["fix"];
        args.extend(paths.iter().map(String::as_str));
        assert_eq!(disk.run(&args), (2, report));
        assert_eq!(disk.flushSizes(), [publications.len()]);
        assert_eq!(disk.events("publish"), publications);
        for path in paths {
            assert_eq!(
                disk.contents(&path),
                if changed.contains(&path) {
                    "let value = 1"
                } else {
                    "let value=1"
                }
            );
        }
        disk.assertReleased();
    }
}

#[test]
fn aReservedTemporaryNameDoesNotConsumeTheFollowingFilesSlot() {
    let disk = Volume::new(&Trio, &[]);
    {
        let mut state = disk.state.lock().unwrap();
        state.put(".sift-0.tmp", b"existing", 0o640, 1);
        state.put(".sift-1-0.tmp", b"second", 0o640, 1);
    }
    assert_eq!(disk.run(&["fix", "A", "B", "C"]), (0, String::new()));
    assert_eq!(
        disk.events("write"),
        [
            "write .sift-1.tmp",
            "write .sift-1-1.tmp",
            "write .sift-2-0.tmp"
        ]
    );
    assert_eq!(disk.contents(".sift-0.tmp"), "existing");
    assert_eq!(disk.contents(".sift-1-0.tmp"), "second");
    assert_eq!(disk.contents("A"), "let a = 1");
    assert_eq!(disk.contents("B"), "let b = 2");
    assert_eq!(disk.contents("C"), "let c = 3");
    let state = disk.state.lock().unwrap();
    assert_eq!(state.items.len(), 5);
    assert_eq!(state.live, 0);
    assert!(state.locked.is_empty());
}

//! File operations cross the domain boundary once per accepted revision.
mod Support;

use Domain::{SourceReading, SourceWriting};
use LocalFiles::{FileReader, FileWriter};
use Support::{Disk, Fault};

#[test]
fn originalAndReplacementReachOnlyTheirIntendedHandles() {
    let disk = Disk::new(b"let x=1");
    let path = "My Folder/π.swift";
    let reader = FileReader::new(&disk);
    let writer = FileWriter::new(&disk);
    assert_eq!(reader.read(path).unwrap(), "let x=1");
    assert_eq!(
        *disk.events.borrow(),
        [
            "source entry",
            "open My Folder/π.swift false",
            "source handle",
            "read source 8",
            "source handle",
            "source entry"
        ]
    );
    disk.events.borrow_mut().clear();
    assert_eq!(writer.replace(path, "let x=1", "let x = 1"), Ok(()));
    assert_eq!(
        *disk.events.borrow(),
        [
            "source entry",
            "open My Folder/π.swift true",
            "lock source",
            "source handle",
            "read source 8",
            "source handle",
            "source entry",
            "create My Folder/.sift-0.tmp",
            "lock stage",
            "stage handle",
            "write let x = 1",
            "mode 750",
            "synchronize",
            "stage handle",
            "read stage 10",
            "stage handle",
            "stage entry",
            "read source 8",
            "source handle",
            "source entry",
            "stage entry",
            "source entry",
            "rename My Folder/.sift-0.tmp My Folder/π.swift"
        ]
    );
    assert_eq!(reader.read(path).unwrap(), "let x = 1");
    assert_eq!(disk.live.get(), 0);
    assert!(disk.temporary.borrow().is_none());
}

#[test]
fn failedPublicationAndConcurrentChangesPreserveTheCurrentFile() {
    for (fault, reason) in [
        (Fault::create, "No space"),
        (Fault::write, "Stage failed"),
        (Fault::permission, "Permission denied"),
        (Fault::sync, "Sync failed"),
        (Fault::stageRead, "Stage read failed"),
        (Fault::publish, "Rename failed"),
        (Fault::sourceChanged, "File contents changed"),
        (Fault::entryChanged, "File changed while reading"),
        (Fault::swapped, "Source changed before replacement"),
        (Fault::stagedBytes, "File contents changed"),
        (Fault::mode, "Cannot preserve file ownership or permissions"),
        (
            Fault::changedOwner,
            "Cannot preserve file ownership or permissions",
        ),
        (
            Fault::changedGroup,
            "Cannot preserve file ownership or permissions",
        ),
        (
            Fault::stagedHardLink,
            "Cannot preserve file ownership or permissions",
        ),
        (
            Fault::stagedDevice,
            "Cannot preserve file ownership or permissions",
        ),
        (Fault::stageLocked, "Busy"),
        (Fault::lateStage, "Temporary file changed"),
    ] {
        let mut disk = Disk::new(b"let x=1");
        disk.fault = fault;
        let result = FileWriter::new(&disk).replace("A.swift", "let x=1", "let x = 1");
        assert_eq!(result.unwrap_err(), reason, "{fault:?}");
        let expected = if fault == Fault::sourceChanged {
            b"let x=9"
        } else {
            b"let x=1"
        };
        assert_eq!(*disk.source.borrow(), expected);
        assert_eq!(disk.live.get(), 0);
        assert!(disk.temporary.borrow().is_none());
        let events = disk.events.borrow();
        assert_eq!(
            events
                .iter()
                .filter(|event| event.starts_with("rename "))
                .count(),
            usize::from(fault == Fault::publish)
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| event.as_str() == "remove .sift-0.tmp")
                .count(),
            usize::from(fault != Fault::create)
        );
    }
}

#[test]
fn generatedUnicodeAndLineEndingsRoundTripWithNoSecondPublication() {
    for n in 0..=64 {
        for ending in ["", "\n", "\r", "\r\n"] {
            let a = format!("\u{feff}let k=\"{}\"{ending}", "🍏".repeat(n));
            let b = format!("\u{feff}let k = \"{}\"{ending}", "🍏".repeat(n));
            let disk = Disk::new(a.as_bytes());
            let writer = FileWriter::new(&disk);
            assert_eq!(writer.replace("A", &a, &b), Ok(()));
            assert_eq!(FileReader::new(&disk).read("A").unwrap(), b);
            assert_eq!(writer.replace("A", &b, &b), Ok(()));
            assert_eq!(disk.attempts.get(), 1);
            assert_eq!(disk.live.get(), 0);
        }
    }
}

#[test]
fn staleWriterCannotPublishAfterAnotherWriterCommits() {
    let disk = Disk::new(b"let n=1");
    let reader = FileReader::new(&disk);
    let first = reader.read("file").unwrap();
    let second = reader.read("file").unwrap();
    assert_eq!(
        FileWriter::new(&disk).replace("file", &first, "let n=2"),
        Ok(())
    );
    assert_eq!(
        FileWriter::new(&disk)
            .replace("file", &second, "let n=3")
            .unwrap_err(),
        "File contents changed"
    );
    assert_eq!(*disk.source.borrow(), b"let n=2");
    assert_eq!(disk.attempts.get(), 1);
    assert_eq!(disk.live.get(), 0);
}
#[test]
fn eachStageFailureStopsBeforeTheNextSideEffect() {
    for (fault, last, error) in [
        (Fault::stageLocked, "lock stage", "Busy"),
        (Fault::write, "write b", "Stage failed"),
        (Fault::permission, "mode 750", "Permission denied"),
        (Fault::sync, "synchronize", "Sync failed"),
        (Fault::stageRead, "read stage 2", "Stage read failed"),
        (Fault::publish, "rename .sift-0.tmp A", "Rename failed"),
    ] {
        let mut disk = Disk::new(b"a");
        disk.fault = fault;
        assert_eq!(
            FileWriter::new(&disk).replace("A", "a", "b").unwrap_err(),
            error
        );
        let events = disk.events.borrow();
        let index = events.iter().position(|event| event == last).unwrap();
        assert_eq!(
            &events[index + 1..],
            ["stage handle", "stage entry", "remove .sift-0.tmp"]
        );
        assert_eq!(*disk.source.borrow(), b"a");
        assert_eq!(disk.live.get(), 0);
        assert!(disk.temporary.borrow().is_none());
    }
}

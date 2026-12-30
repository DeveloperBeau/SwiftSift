//! Local file errors are deterministic at the file access boundary.
mod Support;

use Domain::{SourceReading, SourceWriting};
use LocalFiles::{FileReader, FileWriter};
use Support::{Disk, Fault};

#[test]
fn regularFilesPreserveEveryByteAndRejectInvalidUTF8() {
    for text in ["", "let π=1\r\n", "\u{feff}a\0b", "no newline"] {
        let disk = Disk::new(text.as_bytes());
        let reader = FileReader::new(&disk);
        assert_eq!(reader.read("A.swift").unwrap(), text);
        assert_eq!(disk.live.get(), 0);
        assert_eq!(disk.attempts.get(), 0);
        disk.source.replace(vec![0xff]);
        assert_eq!(reader.read("A.swift").unwrap_err(), "Source is not UTF-8");
        assert_eq!(disk.live.get(), 0);
    }
}

#[test]
fn errorsAndChangedBytesNeverCreateAnOutput() {
    let mut disk = Disk::new(b"let x=1");
    disk.fault = Fault::read;
    assert_eq!(FileReader::new(&disk).read("X").unwrap_err(), "Read failed");
    assert_eq!(
        FileWriter::new(&disk)
            .replace("X", "let x=1", "let x = 1")
            .unwrap_err(),
        "Read failed"
    );
    disk.fault = Fault::locked;
    assert_eq!(
        FileWriter::new(&disk)
            .replace("X", "let x=1", "let x = 1")
            .unwrap_err(),
        "Busy"
    );
    assert_eq!(FileReader::new(&disk).read("X").unwrap(), "let x=1");
    disk.fault = Fault::none;
    let writer = FileWriter::new(&disk);
    assert_eq!(
        writer.replace("X", "let x=2", "let x = 2").unwrap_err(),
        "File contents changed"
    );
    assert!(writer.replace("X", "let x=1", "let x=1").is_ok());
    assert_eq!(disk.live.get(), 0);
    assert_eq!(disk.attempts.get(), 0);
}

#[test]
fn unsupportedEntriesAndSpecialModesFailBeforeStaging() {
    let mut disk = Disk::new(b"let x=1");
    disk.isRegular = false;
    assert_eq!(
        FileReader::new(&disk).read("X").unwrap_err(),
        "Expected a regular source file"
    );
    assert_eq!(
        FileWriter::new(&disk)
            .replace("X", "let x=1", "let x = 1")
            .unwrap_err(),
        "Expected a regular source file"
    );
    assert_eq!(*disk.events.borrow(), ["source entry", "source entry"]);
    disk.isRegular = true;
    for (mode, links) in [(0o444, 1), (0o6755, 1), (0o1750, 1), (0o755, 2), (0o700, 0)] {
        disk.mode = mode;
        disk.links = links;
        assert_eq!(
            FileWriter::new(&disk)
                .replace("X", "let x=1", "let x = 1")
                .unwrap_err(),
            "Expected a writable file with one link and no special mode bits",
            "{mode:o} {links}"
        );
        assert_eq!(FileReader::new(&disk).read("X").unwrap(), "let x=1");
    }
    assert_eq!(disk.attempts.get(), 0);
    assert_eq!(disk.live.get(), 0);
}

#[test]
fn generatedCollisionsAreBoundedAndNeverRemoveAnExistingFile() {
    for count in 0..=66 {
        let mut disk = Disk::new(b"a");
        disk.collisions = count;
        let result = FileWriter::new(&disk).replace("Test A.swift", "a", "b");
        assert_eq!(disk.attempts.get(), (count + 1).min(64));
        if count < 64 {
            assert_eq!(result, Ok(()));
            assert_eq!(*disk.source.borrow(), b"b");
            let name = format!("rename .sift-{count}.tmp Test A.swift");
            assert_eq!(disk.events.borrow().last().unwrap(), &name);
        } else {
            assert_eq!(result.unwrap_err(), "No temporary file available");
            assert_eq!(*disk.source.borrow(), b"a");
        }
        assert!(disk.temporary.borrow().is_none());
        assert!(
            !disk
                .events
                .borrow()
                .iter()
                .any(|event| event.starts_with("remove"))
        );
        assert_eq!(disk.live.get(), 0);
    }
}

#[test]
fn cleanupErrorsAreReportedWithoutDeletingForeignEntries() {
    for (fault, reason) in [
        (
            Fault::stageType,
            "Expected a private temporary file with matching ownership. Cleanup failed. Temporary file was replaced",
        ),
        (
            Fault::lateType,
            "Cannot preserve file ownership or permissions. Cleanup failed. Temporary file was replaced",
        ),
        (
            Fault::foreignDevice,
            "File changed while reading. Cleanup failed. Temporary file was replaced",
        ),
        (
            Fault::foreignType,
            "File changed while reading. Cleanup failed. Temporary file was replaced",
        ),
        (Fault::lostStage, "Lost entry. Cleanup failed. Lost entry"),
        (
            Fault::cleanup,
            "Stage failed. Cleanup failed. Remove failed",
        ),
        (
            Fault::stagedIdentity,
            "File changed while reading. Cleanup failed. Temporary file was replaced",
        ),
    ] {
        let mut disk = Disk::new(b"let x=1");
        disk.fault = fault;
        let result = FileWriter::new(&disk).replace("A.swift", "let x=1", "let x = 1");
        assert_eq!(result.unwrap_err(), reason);
        assert!(disk.temporary.borrow().is_some());
        assert_eq!(*disk.source.borrow(), b"let x=1");
        assert_eq!(disk.live.get(), 0);
    }
}

#[test]
fn mismatchedMetadataAndShortOrGrowingReadsFailClosed() {
    for (fault, reason) in [
        (Fault::missing, "Missing"),
        (Fault::open, "Open failed"),
        (Fault::handleChanged, "File changed while reading"),
        (Fault::capacity, "Source length exceeds addressable memory"),
        (Fault::wrongHandle, "Source changed while opening"),
        (Fault::shortRead, "File changed while reading"),
        (Fault::longRead, "File changed while reading"),
        (Fault::changedDevice, "File changed while reading"),
        (Fault::changedTime, "File changed while reading"),
        (Fault::changedStatus, "File changed while reading"),
        (Fault::tooLong, "Source length exceeds addressable memory"),
    ] {
        let mut disk = Disk::new(b"abc");
        disk.fault = fault;
        assert_eq!(
            FileReader::new(&disk).read("File.swift").unwrap_err(),
            reason,
            "{fault:?}"
        );
        if matches!(fault, Fault::tooLong | Fault::capacity) {
            assert!(
                !disk
                    .events
                    .borrow()
                    .iter()
                    .any(|event| event.starts_with("read "))
            );
        }
        assert_eq!(disk.live.get(), 0);
        assert_eq!(disk.attempts.get(), 0);
    }
}

#[test]
fn noBytesReachATemporaryWithExcessPermissionsOrWrongOwner() {
    for fault in [
        Fault::stagedMode,
        Fault::stagedLinks,
        Fault::stagedLength,
        Fault::owner,
        Fault::group,
    ] {
        let mut disk = Disk::new(b"abc");
        disk.fault = fault;
        let result = FileWriter::new(&disk).replace("File.swift", "abc", "secret");
        assert_eq!(
            result.unwrap_err(),
            "Expected a private temporary file with matching ownership",
            "{fault:?}"
        );
        assert!(
            !disk
                .events
                .borrow()
                .iter()
                .any(|event| event.starts_with("write "))
        );
        assert_eq!(disk.attempts.get(), 1);
        assert_eq!(disk.live.get(), 0);
        assert!(disk.temporary.borrow().is_none());
        assert_eq!(*disk.source.borrow(), b"abc");
    }
}

#[test]
fn invalidTargetsNeverOpenAndTheTargetCannotBecomeItsOwnTemporary() {
    let disk = Disk::new(b"a");
    let writer = FileWriter::new(&disk);
    for invalid in ["", ".", "..", "Dir/.."] {
        assert_eq!(
            writer.replace(invalid, "a", "b").unwrap_err(),
            "Expected a source file name"
        );
    }
    assert!(disk.events.borrow().is_empty());
    assert_eq!(writer.replace("Dir/.sift-0.tmp", "a", "b"), Ok(()));
    assert_eq!(
        disk.events.borrow().last().unwrap(),
        "rename Dir/.sift-1.tmp Dir/.sift-0.tmp"
    );
    assert_eq!(disk.attempts.get(), 1);
    assert_eq!(disk.live.get(), 0);
}

#[test]
fn aStaleSourceOfAnotherLengthIsRejectedWithoutReadingItsContents() {
    let disk = Disk::new(b"longer source");
    assert_eq!(
        FileWriter::new(&disk)
            .replace("File.swift", "short", "correct")
            .unwrap_err(),
        "File contents changed"
    );
    assert_eq!(
        *disk.events.borrow(),
        [
            "source entry",
            "open File.swift true",
            "lock source",
            "source handle"
        ]
    );
    assert_eq!(disk.live.get(), 0);
    assert_eq!(disk.attempts.get(), 0);
}
#[test]
fn matchingStaleArgumentsStillRequireTheCurrentFile() {
    let disk = Disk::new(b"abc");
    assert_eq!(
        FileWriter::new(&disk)
            .replace("A", "123", "123")
            .unwrap_err(),
        "File contents changed"
    );
    assert_eq!(disk.live.get(), 0);
    assert_eq!(disk.attempts.get(), 0);
    assert_eq!(*disk.source.borrow(), b"abc");
}

#[test]
fn everyOrdinaryOctalModeIsPreservedOnlyWithAWriteBit() {
    for mode in 0..=0o777 {
        let mut disk = Disk::new(b"");
        disk.mode = mode;
        let writer = FileWriter::new(&disk);
        let result = writer.replace("A", "", "B");
        if mode & 0o222 == 0 {
            assert_eq!(
                result.unwrap_err(),
                "Expected a writable file with one link and no special mode bits"
            );
            assert_eq!(disk.attempts.get(), 0);
        } else {
            assert_eq!(result, Ok(()));
            assert!(disk.events.borrow().contains(&format!("mode {mode:o}")));
            assert_eq!(*disk.source.borrow(), b"B");
            assert_eq!(writer.replace("A", "B", ""), Ok(()));
            assert_eq!(*disk.source.borrow(), b"");
            assert_eq!(disk.attempts.get(), 2);
        }
        assert_eq!(disk.live.get(), 0);
        assert!(disk.temporary.borrow().is_none());
    }
}

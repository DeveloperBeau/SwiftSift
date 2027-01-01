//! File operations cross the domain boundary once per accepted revision.
mod Support;

use Domain::{SourceReading, SourceWriting};
use LocalFiles::{FileAccessing, FileReader, FileWriter};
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

#[test]
fn identityChecksUseBothNumbersWithoutGuessingFromThePath() {
    let input = "let π = 4";
    let fixed = "let π = 4\n";
    for target in ["X", "profile-alias", "Folder/π"] {
        for device in [9, 0, u64::MAX, 8, 9] {
            for number in [12, 23, 0, u64::MAX, 12] {
                let mut disk = Disk::new(input.as_bytes());
                disk.protected = Some((device, number));
                let reader = FileReader::new(&disk);
                let writer = FileWriter::new(&disk);
                let isSameFile = (device, number) == (9, 12);
                let read = reader.readDistinct(target, "profile");
                let write = writer.replaceDistinct(target, input, fixed, "profile");
                if isSameFile {
                    assert_eq!(
                        read,
                        Err("The source and protected file are the same".into())
                    );
                    assert_eq!(
                        write,
                        Err("The source and protected file are the same".into())
                    );
                    assert_eq!(
                        *disk.events.borrow(),
                        [
                            "source entry",
                            "profile entry",
                            "source entry",
                            "profile entry"
                        ]
                    );
                    assert_eq!(*disk.source.borrow(), input.as_bytes());
                } else {
                    assert_eq!(read, Ok(input.to_owned()));
                    assert_eq!(write, Ok(()));
                    assert_eq!(*disk.source.borrow(), fixed.as_bytes());
                    let events = disk.events.borrow();
                    assert_eq!(events.iter().filter(|e| *e == "profile entry").count(), 4);
                    assert_eq!(
                        events.iter().filter(|e| e.starts_with("rename ")).count(),
                        1
                    );
                    assert_eq!(events[1], "profile entry");
                    assert_eq!(events[7], "profile entry");
                    assert_eq!(events[9], "profile entry");
                    assert_eq!(events[events.len() - 3], "profile entry");
                }
                assert!(disk.temporary.borrow().is_none());
                assert_eq!(disk.live.get(), 0);
            }
        }
    }
}

#[test]
fn failuresOfTheProtectedPathCannotLeakBytesOrPublishAReplacement() {
    for (fault, reason, isLate) in [
        (
            Fault::missingProfile,
            "Cannot inspect protected file: Missing profile",
            false,
        ),
        (
            Fault::profileType,
            "Expected a regular protected file",
            false,
        ),
        (
            Fault::profileAlias,
            "The source and protected file are the same",
            true,
        ),
        (
            Fault::lostProfile,
            "Cannot inspect protected file: Missing profile",
            true,
        ),
        (
            Fault::changedProfileType,
            "Expected a regular protected file",
            true,
        ),
    ] {
        for action in ["read", "replace", "unchanged"] {
            let mut disk = Disk::new(b"x");
            disk.protected = Some((9, 100));
            disk.fault = fault;
            let result = match action {
                "read" => FileReader::new(&disk)
                    .readDistinct("A.swift", "profile")
                    .map(|_| ()),
                "replace" => {
                    FileWriter::new(&disk).replaceDistinct("A.swift", "x", "x\n", "profile")
                }
                _ => FileWriter::new(&disk).replaceDistinct("A.swift", "x", "x", "profile"),
            };
            assert_eq!(result, Err(reason.into()), "{fault:?} {action}");
            let events = disk.events.borrow();
            assert_eq!(
                events.iter().filter(|e| *e == "profile entry").count(),
                if isLate { 2 } else { 1 }
            );
            assert!(!events.iter().any(|e| e.starts_with("rename ")));
            assert_eq!(
                events.iter().filter(|e| e.starts_with("remove ")).count(),
                usize::from(isLate && action == "replace")
            );
            if !isLate {
                assert_eq!(*events, ["source entry", "profile entry"]);
            }
            assert_eq!(*disk.source.borrow(), b"x");
            assert!(disk.temporary.borrow().is_none());
            assert_eq!(disk.live.get(), 0);
        }
    }
}

#[test]
fn anUnchangedProtectedWriteStillChecksBothPathsAndSkipsStaging() {
    let mut disk = Disk::new(b"text");
    disk.protected = Some((8, 12));
    let writer = FileWriter::new(&disk);
    for alternate in ["profile", "A.swift", "profile"] {
        let isAccepted = alternate == "profile";
        let result = writer.replaceDistinct("A.swift", "text", "text", alternate);
        if isAccepted {
            assert_eq!(result, Ok(()));
            assert_eq!(
                *disk.events.borrow(),
                [
                    "source entry",
                    "profile entry",
                    "open A.swift true",
                    "lock source",
                    "source handle",
                    "read source 5",
                    "source handle",
                    "source entry",
                    "profile entry"
                ]
            );
        } else {
            assert_eq!(
                result,
                Err("The source and protected file are the same".into())
            );
            assert_eq!(*disk.events.borrow(), ["source entry", "source entry"]);
        }
        disk.events.borrow_mut().clear();
        assert!(disk.temporary.borrow().is_none());
        assert_eq!(*disk.source.borrow(), b"text");
        assert_eq!(disk.live.get(), 0);
    }
}

#[test]
fn aProtectedReadOrWriteStillRejectsInvalidSourceData() {
    for bytes in [&b"\xff"[..], &b"\0\xc2"[..]] {
        let mut disk = Disk::new(bytes);
        disk.protected = Some((10, 12));
        assert_eq!(
            FileReader::new(&disk).readDistinct("A", "profile"),
            Err("Source is not UTF-8".into())
        );
        assert_eq!(disk.live.get(), 0);
        assert_eq!(*disk.source.borrow(), bytes);
    }
    for (old, revised) in [("x", "ok"), ("y", "y"), ("xx", "x")] {
        let mut disk = Disk::new(b"z");
        disk.protected = Some((9, 100));
        assert_eq!(
            FileWriter::new(&disk).replaceDistinct("A", old, revised, "profile"),
            Err("File contents changed".into())
        );
        assert_eq!(*disk.source.borrow(), b"z");
        assert_eq!(disk.attempts.get(), 0);
        assert_eq!(disk.live.get(), 0);
        assert_eq!(
            FileReader::new(&disk).readDistinct("A", "profile"),
            Ok("z".into())
        );
    }
}

#[test]
fn protectingAProfileRetainsTheLastSourceAndStageChecks() {
    for (fault, reason) in [
        (Fault::swapped, "Source changed before replacement"),
        (Fault::lateStage, "Temporary file changed"),
        (Fault::sourceChanged, "File contents changed"),
        (Fault::locked, "Busy"),
        (Fault::stageLocked, "Busy"),
        (Fault::publish, "Rename failed"),
    ] {
        let mut disk = Disk::new(b"let x=1");
        disk.protected = Some((9, 100));
        disk.fault = fault;
        let result =
            FileWriter::new(&disk).replaceDistinct("A.swift", "let x=1", "let x = 1", "profile");
        assert_eq!(result, Err(reason.into()), "{fault:?}");
        let expected = if fault == Fault::sourceChanged {
            b"let x=9"
        } else {
            b"let x=1"
        };
        assert_eq!(*disk.source.borrow(), expected);
        assert!(disk.temporary.borrow().is_none());
        assert_eq!(disk.live.get(), 0);
        let events = disk.events.borrow();
        assert_eq!(
            events.iter().filter(|e| e.starts_with("remove ")).count(),
            usize::from(fault != Fault::locked)
        );
        assert_eq!(
            events.iter().filter(|e| e.starts_with("rename ")).count(),
            usize::from(fault == Fault::publish)
        );
        assert_eq!(
            events.iter().filter(|e| *e == "profile entry").count(),
            1 + usize::from(matches!(fault, Fault::swapped | Fault::publish))
        );
    }
}

#[test]
fn aProtectedRequestCannotOpenAMissingOrNonregularSource() {
    for (fault, isRegular, reason) in [
        (Fault::missing, true, "Missing"),
        (Fault::none, false, "Expected a regular source file"),
    ] {
        let mut disk = Disk::new(b"before");
        disk.isRegular = isRegular;
        disk.fault = fault;
        disk.protected = Some((9, 100));
        let reader = FileReader::new(&disk);
        let writer = FileWriter::new(&disk);
        assert_eq!(reader.readDistinct("source", "profile"), Err(reason.into()));
        assert_eq!(
            writer.replaceDistinct("source", "before", "after", "profile"),
            Err(reason.into())
        );
        assert_eq!(*disk.events.borrow(), ["source entry", "source entry"]);
        assert_eq!(*disk.source.borrow(), b"before");
        assert_eq!(disk.attempts.get(), 0);
        assert_eq!(disk.live.get(), 0);
    }
}

#[test]
fn distinctAccessPreservesTheExactRevisionAndNeverAssumesAProfileName() {
    for value in ["", " \t", "\u{feff}let é = 4\r\n", "π\n", "a\0b"] {
        let mut disk = Disk::new(value.as_bytes());
        disk.protected = Some((10, 12));
        let reader = FileReader::new(&disk);
        let writer = FileWriter::new(&disk);
        for (key, isAlias) in [
            ("profile", false),
            ("other", true),
            ("A", true),
            ("profile", false),
        ] {
            let read = reader.readDistinct("A", key);
            let write = writer.replaceDistinct("A", value, value, key);
            if isAlias {
                assert_eq!(
                    read,
                    Err("The source and protected file are the same".into())
                );
                assert_eq!(
                    write,
                    Err("The source and protected file are the same".into())
                );
                assert_eq!(*disk.events.borrow(), ["source entry"; 4]);
            } else {
                assert_eq!(read, Ok(value.to_owned()));
                assert_eq!(write, Ok(()));
                assert_eq!(
                    disk.events
                        .borrow()
                        .iter()
                        .filter(|x| *x == "profile entry")
                        .count(),
                    4
                );
            }
            disk.events.borrow_mut().clear();
            assert_eq!(*disk.source.borrow(), value.as_bytes());
            assert_eq!(disk.attempts.get(), 0);
            assert_eq!(disk.live.get(), 0);
        }
    }
}

#[test]
fn aDefaultAdapterDeclinesGroupsAndSynchronizesEachFileItself() {
    for (fault, expected) in [
        (Fault::none, Ok(())),
        (Fault::sync, Err("Sync failed".into())),
    ] {
        let mut disk = Disk::new(b"old");
        disk.fault = fault;
        assert_eq!(disk.groupCapacity(32), 0);
        let mut file = disk
            .create(std::path::Path::new("Temporary"))
            .unwrap()
            .unwrap();
        disk.write(&mut file, "new").unwrap();
        assert_eq!(disk.synchronizeForGroup(&file, "new"), expected);
        assert_eq!(
            *disk.events.borrow(),
            ["create Temporary", "write new", "synchronize"]
        );
        drop(file);
        assert_eq!(disk.live.get(), 0);
    }
}

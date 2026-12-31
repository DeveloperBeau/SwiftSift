use super::Fault;
use super::Handles::Handle;
use LocalFiles::{FileAccessing, FileMetadata};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct Disk {
    pub source: RefCell<Vec<u8>>,
    pub mode: u32,
    pub links: u64,
    pub isRegular: bool,
    pub protected: Option<(u64, u64)>,
    pub fault: Fault,
    pub collisions: usize,
    pub attempts: Cell<usize>,
    pub temporary: RefCell<Option<PathBuf>>,
    pub events: RefCell<Vec<String>>,
    pub live: Rc<Cell<usize>>,
    stage: RefCell<Vec<u8>>,
    stagedMode: Cell<u32>,
    reads: Cell<usize>,
    checks: Cell<usize>,
    isPrepared: Cell<bool>,
}

impl Disk {
    pub fn new(source: &[u8]) -> Self {
        Self {
            source: RefCell::new(source.into()),
            mode: 0o750,
            links: 1,
            isRegular: true,
            protected: None,
            fault: Fault::none,
            collisions: 0,
            attempts: Cell::new(0),
            temporary: RefCell::new(None),
            events: RefCell::new(Vec::new()),
            live: Rc::new(Cell::new(0)),
            stage: RefCell::new(vec![]),
            stagedMode: Cell::new(0o600),
            reads: Cell::new(0),
            checks: Cell::new(0),
            isPrepared: Cell::new(false),
        }
    }
    fn handle(&self, isStaged: bool) -> Handle {
        self.live.set(self.live.get() + 1);
        Handle {
            isStaged,
            live: Rc::clone(&self.live),
        }
    }
    fn record(&self, event: &str) {
        self.events.borrow_mut().push(event.into());
    }
    fn details(&self, isStaged: bool) -> FileMetadata {
        let isPrepared = isStaged && self.isPrepared.get();
        let hasChanged = !isStaged && self.reads.get() > 0;
        let mut value = FileMetadata {
            modified: if hasChanged && self.fault == Fault::changedTime {
                (123, 5)
            } else {
                (123, 0)
            },
            changed: if hasChanged && self.fault == Fault::changedStatus {
                (8, 1)
            } else {
                (8, 0)
            },
            device: 9,
            number: if isStaged { 17 } else { 12 },
            links: if isStaged { 1 } else { self.links },
            owner: if isStaged && self.fault == Fault::owner {
                4
            } else {
                5
            },
            group: if isStaged && self.fault == Fault::group {
                6
            } else {
                7
            },
            mode: if isStaged {
                self.stagedMode.get()
            } else {
                self.mode
            },
            isRegular: isStaged || self.isRegular,
            length: if isStaged {
                self.stage.borrow().len()
            } else {
                self.source.borrow().len()
            } as u64,
        };
        if isStaged && !isPrepared {
            if self.fault == Fault::stagedLinks {
                value.links = 2;
            }
            if self.fault == Fault::stagedLength {
                value.length = 1;
            }
            if self.fault == Fault::stagedMode {
                value.mode = 0o644;
            }
        }
        if isPrepared {
            if self.fault == Fault::changedOwner {
                value.owner = 9;
            }
            if self.fault == Fault::changedGroup {
                value.group = 9;
            }
            if self.fault == Fault::stagedHardLink {
                value.links = 2;
            }
            if self.fault == Fault::stagedDevice {
                value.device = 100;
            }
        }
        if !isStaged && self.fault == Fault::tooLong {
            value.length = u64::MAX;
        }
        if !isStaged && self.fault == Fault::capacity {
            value.length = isize::MAX as u64;
        }
        if isStaged
            && (self.fault == Fault::stageType && !isPrepared
                || self.fault == Fault::lateType && isPrepared)
        {
            value.isRegular = false;
        }
        if hasChanged && self.fault == Fault::changedDevice {
            value.device = 2;
        }
        value
    }
}

impl FileAccessing for Disk {
    type Handle = Handle;

    fn entry(&self, path: &Path) -> Result<FileMetadata, String> {
        if path == Path::new("profile") {
            self.record("profile entry");
            if let Some((device, number)) = self.protected {
                let mut entry = self.details(false);
                // An alias still refers to this source after an unrelated metadata change.
                entry.modified = (456, 0);
                entry.isRegular = true;
                let isLate = self.reads.get() != 0;
                if self.fault == Fault::missingProfile || isLate && self.fault == Fault::lostProfile
                {
                    return Err("Missing profile".into());
                }
                if !(isLate && self.fault == Fault::profileAlias) {
                    entry.device = device;
                    entry.number = number;
                }
                if self.fault == Fault::profileType
                    || isLate && self.fault == Fault::changedProfileType
                {
                    entry.isRegular = false;
                }
                return Ok(entry);
            }
        }
        let isStaged = self.temporary.borrow().as_deref() == Some(path);
        self.record(if isStaged {
            "stage entry"
        } else {
            "source entry"
        });
        let mut item = self.details(isStaged);
        if !isStaged && self.fault == Fault::missing {
            return Err("Missing".into());
        }
        if isStaged {
            self.checks.set(self.checks.get() + 1);
            if self.checks.get() == 2 && self.fault == Fault::lateStage {
                item.length += 1;
            }
            if self.fault == Fault::foreignType {
                item.isRegular = false;
            }
            if self.fault == Fault::foreignDevice {
                item.device = 30;
            }
            if self.fault == Fault::lostStage {
                return Err("Lost entry".into());
            }
        }
        if isStaged && self.fault == Fault::stagedIdentity
            || !isStaged && self.fault == Fault::entryChanged && self.reads.get() > 1
        {
            item.number = 33;
        }
        if !isStaged && self.fault == Fault::swapped && self.reads.get() == 2 {
            self.reads.set(3);
        } else if !isStaged && self.fault == Fault::swapped && self.reads.get() == 3 {
            item.number = 41;
        }
        Ok(item)
    }

    fn metadata(&self, file: &Handle) -> Result<FileMetadata, String> {
        self.record(if file.isStaged {
            "stage handle"
        } else {
            "source handle"
        });
        let mut value = self.details(file.isStaged);
        if self.fault == Fault::wrongHandle && !file.isStaged {
            value.number = 100;
        }
        if self.fault == Fault::handleChanged && self.reads.get() > 0 {
            value.number = 200;
        }
        Ok(value)
    }

    fn open(&self, path: &Path, willReplace: bool) -> Result<Handle, String> {
        self.record(&format!("open {} {willReplace}", path.display()));
        if self.fault == Fault::open {
            return Err("Open failed".into());
        }
        Ok(self.handle(false))
    }

    fn lock(&self, file: &Handle) -> Result<(), String> {
        self.record(if file.isStaged {
            "lock stage"
        } else {
            "lock source"
        });
        if file.isStaged && self.fault == Fault::stageLocked
            || !file.isStaged && self.fault == Fault::locked
        {
            return Err("Busy".into());
        }
        Ok(())
    }

    fn bytes(&self, file: &mut Handle, limit: u64) -> Result<Vec<u8>, String> {
        self.record(&format!(
            "read {} {limit}",
            if file.isStaged { "stage" } else { "source" }
        ));
        if self.fault == Fault::stageRead && file.isStaged {
            return Err("Stage read failed".into());
        }
        if self.fault == Fault::read {
            return Err("Read failed".into());
        }
        let mut bytes = if file.isStaged {
            self.stage.borrow().clone()
        } else {
            self.reads.set(self.reads.get() + 1);
            self.source.borrow().clone()
        };
        if self.fault == Fault::shortRead {
            bytes.pop();
        }
        if self.fault == Fault::longRead {
            bytes.extend([1, 2, 3]);
        }
        bytes.truncate(limit as usize);
        Ok(bytes)
    }

    fn create(&self, path: &Path) -> Result<Option<Handle>, String> {
        self.record(&format!("create {}", path.display()));
        self.attempts.set(self.attempts.get() + 1);
        if self.fault == Fault::create {
            return Err("No space".into());
        }
        if self.attempts.get() <= self.collisions {
            return Ok(None);
        }
        assert!(self.temporary.borrow().is_none());
        self.stage.borrow_mut().clear();
        self.stagedMode.set(0o600);
        self.checks.set(0);
        self.isPrepared.set(false);
        self.temporary.replace(Some(path.into()));
        Ok(Some(self.handle(true)))
    }

    fn write(&self, file: &mut Handle, source: &str) -> Result<(), String> {
        assert!(file.isStaged);
        self.record(&format!("write {source}"));
        if self.fault == Fault::write || self.fault == Fault::cleanup {
            self.stage.replace(b"partial".to_vec());
            return Err("Stage failed".into());
        }
        self.isPrepared.set(true);
        self.stage.replace(source.as_bytes().into());
        if self.fault == Fault::sourceChanged {
            self.source.replace(b"let x=9".to_vec());
        }
        if self.fault == Fault::stagedBytes {
            self.stage.replace(b"let x = 8".to_vec());
        }
        Ok(())
    }
    fn setMode(&self, file: &Handle, mode: u32) -> Result<(), String> {
        assert!(file.isStaged);
        self.record(&format!("mode {mode:o}"));
        if self.fault == Fault::permission {
            return Err("Permission denied".into());
        }
        if self.fault != Fault::mode {
            self.stagedMode.set(mode);
        }
        Ok(())
    }

    fn synchronize(&self, file: &Handle) -> Result<(), String> {
        assert!(file.isStaged);
        self.record("synchronize");
        if self.fault == Fault::sync {
            return Err("Sync failed".into());
        }
        Ok(())
    }

    fn publish(&self, temporary: &Path, target: &Path) -> Result<(), String> {
        self.record(&format!(
            "rename {} {}",
            temporary.display(),
            target.display()
        ));
        assert_eq!(self.temporary.borrow().as_deref(), Some(temporary));
        assert_eq!(self.live.get(), 2);
        if self.fault == Fault::publish {
            return Err("Rename failed".into());
        }
        self.source.replace(self.stage.borrow().clone());
        self.temporary.take();
        Ok(())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.record(&format!("remove {}", path.display()));
        assert_eq!(self.temporary.borrow().as_deref(), Some(path));
        assert_ne!(self.fault, Fault::stagedIdentity);
        if self.fault == Fault::cleanup {
            return Err("Remove failed".into());
        }
        self.temporary.take();
        Ok(())
    }
}

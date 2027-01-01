use super::{FileWriter, Stage, withCleanup};
use crate::Access::FileLimit;
use crate::{FileAccessing, FileMetadata};
use Domain::{ReplacementGrouping, RevisedSource};
use std::path::Path;
use std::thread::{self, Scope};

// Each staged file holds a lock on its source and on its replacement.
// End a large group before reading another source. Keep one worker on the caller.
const ByteLimit: usize = 4 * 1024 * 1024;
const WorkerLimit: usize = 6;

struct WriteGroup<'a, F: FileAccessing> {
    writer: &'a FileWriter<'a, F>,
    protected: Option<String>,
    pending: Vec<(RevisedSource, FileMetadata)>,
    capacity: usize,
    retainedBytes: usize,
}

pub(super) fn start<'a, F: FileAccessing + Sync>(
    writer: &'a FileWriter<'a, F>,
    fileCount: usize,
    protected: Option<&str>,
) -> Option<Box<dyn ReplacementGrouping + 'a>>
where
    F::Handle: Send,
{
    let maximum = fileCount.min(FileLimit);
    let capacity = writer.files.groupCapacity(maximum).min(maximum);
    if capacity < 2 {
        return None;
    }
    Some(Box::new(WriteGroup {
        capacity,
        writer,
        protected: protected.map(str::to_owned),
        pending: Vec::new(),
        retainedBytes: 0,
    }))
}

impl<'a, F: FileAccessing> WriteGroup<'a, F> {
    fn isFull(&self) -> bool {
        self.pending.len() >= self.capacity || self.retainedBytes >= ByteLimit
    }

    fn bytesWith(&self, source: &RevisedSource) -> usize {
        self.retainedBytes
            .saturating_add(source.path().len())
            .saturating_add(source.original().len())
            .saturating_add(source.revision().source.len())
    }

    fn overlaps(&self, entry: FileMetadata) -> bool {
        self.pending
            .iter()
            .any(|(_, original)| original.device != entry.device || original.identifies(entry))
    }

    fn prepare(&self, slot: usize) -> Result<Stage<'a, F>, String> {
        let (source, expected) = &self.pending[slot];
        let replacement = &source.revision().source;
        let mut stage = self
            .writer
            .prepare(
                Path::new(source.path()),
                source.original(),
                replacement,
                self.protected.as_deref(),
                Some((slot, *expected)),
            )?
            .ok_or("Expected a changed source")?;
        if let Err(error) = self
            .writer
            .files
            .synchronizeForGroup(&stage.staged, replacement)
        {
            return Err(withCleanup(error, stage.cancel()));
        }
        Ok(stage)
    }
}

impl<'a, F: FileAccessing + Sync> WriteGroup<'a, F>
where
    F::Handle: Send,
{
    fn prepareAll(&self) -> Vec<Result<Stage<'a, F>, String>> {
        prepareInOrder(
            self.pending.len(),
            |slot| self.prepare(slot),
            |scope, work| thread::Builder::new().spawn_scoped(scope, work).map(|_| ()),
        )
    }
}

// Each worker owns a disjoint range of results. On a thread creation error
// only the untouched slots are filled by the caller after all workers finish.
fn prepareInOrder<T: Send>(
    count: usize,
    prepare: impl Fn(usize) -> T + Sync,
    mut start: impl for<'run, 'env> FnMut(
        &'run Scope<'run, 'env>,
        Box<dyn FnOnce() + Send + 'run>,
    ) -> std::io::Result<()>,
) -> Vec<T> {
    let workers = WorkerLimit.min(count.div_ceil(4));
    if workers <= 1 {
        return (0..count).map(prepare).collect();
    }
    let mut slots: Vec<_> = (0..count).map(|_| None).collect();
    let width = count.div_ceil(workers);
    let fill = |start: usize, chunk: &mut [Option<T>]| {
        for (offset, slot) in chunk.iter_mut().enumerate() {
            *slot = Some(prepare(start + offset));
        }
    };
    thread::scope(|scope| {
        let (first, rest) = slots.split_at_mut(width);
        for (index, chunk) in rest.chunks_mut(width).enumerate() {
            let _ = start(
                scope,
                Box::new(move || {
                    fill((index + 1) * width, chunk);
                }),
            );
        }
        fill(0, first);
    });
    slots
        .into_iter()
        .enumerate()
        .map(|(index, slot)| slot.unwrap_or_else(|| prepare(index)))
        .collect()
}

impl<F: FileAccessing + Sync> ReplacementGrouping for WriteGroup<'_, F>
where
    F::Handle: Send,
{
    fn requiresFlushBefore(&self, path: &str) -> bool {
        if self.pending.is_empty() {
            return false;
        }
        self.isFull()
            || match self.writer.files.entry(Path::new(path)) {
                Ok(entry) => !entry.isRegular || self.overlaps(entry),
                Err(_) => true,
            }
    }

    fn requiresFlushFor(&self, source: &RevisedSource) -> bool {
        !self.pending.is_empty() && self.bytesWith(source) > ByteLimit
    }

    fn stage(&mut self, source: RevisedSource) -> Result<(), String> {
        if self.isFull() || self.requiresFlushFor(&source) {
            return Err("Write group is full".into());
        }
        if !source.revision().findings.is_empty() {
            return Err("Report findings before grouping another source".into());
        }
        if !source.hasChanges() {
            return Ok(());
        }
        let entry = self.writer.files.entry(Path::new(source.path()))?;
        if !entry.isRegular || self.overlaps(entry) {
            return Err("File identity changed before grouping".into());
        }
        self.retainedBytes = self.bytesWith(&source);
        self.pending.push((source, entry));
        Ok(())
    }

    fn finish(&mut self, reportFailure: &mut dyn FnMut(&str, &str) -> bool) {
        if self.pending.is_empty() {
            return;
        }
        let stages = self.prepareAll();
        // Each successful stage completed a synchronous write on the same device.
        // One full flush must finish before the first target can be replaced.
        let synchronized = stages
            .iter()
            .rev()
            .find_map(|result| result.as_ref().ok())
            .map_or(Ok(()), |last| self.writer.files.synchronize(&last.staged));
        self.retainedBytes = 0;
        for ((source, _), stage) in self.pending.drain(..).zip(stages) {
            let result = stage.and_then(|stage| {
                self.writer.publish(
                    stage,
                    Path::new(source.path()),
                    source.original(),
                    &source.revision().source,
                    self.protected.as_deref(),
                    synchronized.clone(),
                )
            });
            if let Err(reason) = result
                && !reportFailure(source.path(), &reason)
            {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::prepareInOrder;
    use std::sync::Mutex;

    #[test]
    fn boundedWorkersLeaveOnlyUnstartedSlotsForTheCaller() {
        for (count, background, width) in [
            (0, 0, 0),
            (1, 0, 1),
            (4, 0, 4),
            (5, 1, 3),
            (8, 1, 4),
            (9, 2, 3),
            (20, 4, 4),
            (21, 5, 4),
            (64, 5, 11),
            (257, 5, 43),
            (4, 0, 4),
        ] {
            for failEvery in [0, 1, 2, 3, 0] {
                let calls = Mutex::new(Vec::new());
                let mut attempts = 0;
                let output = prepareInOrder(
                    count,
                    |index| {
                        calls.lock().unwrap().push(index);
                        17 + index * 3
                    },
                    |_, work| {
                        attempts += 1;
                        if failEvery != 0 && attempts % failEvery == 0 {
                            return Err(std::io::Error::other("Cannot start"));
                        }
                        work();
                        Ok(())
                    },
                );
                assert_eq!(attempts, background);
                assert_eq!(output, (0..count).map(|i| 17 + i * 3).collect::<Vec<_>>());
                let mut expected = Vec::new();
                let mut remaining = Vec::new();
                for worker in 1..=background {
                    let range = worker * width..((worker + 1) * width).min(count);
                    if failEvery != 0 && worker % failEvery == 0 {
                        remaining.extend(range);
                    } else {
                        expected.extend(range);
                    }
                }
                expected.extend(0..width);
                expected.extend(remaining);
                assert_eq!(calls.into_inner().unwrap(), expected);
            }
        }
    }
}

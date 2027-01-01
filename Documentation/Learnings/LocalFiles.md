# Local files

## Stale sources

- Trap. Equal lengths do not prove that two reads saw the same source.
- Evidence. The first writer changes a single digit. The second writer still holds the old digit and a matching length.
- Rule. Check the bytes of the locked file before staging and again before replacement.

## Temporary ownership

- Trap. A path created by this operation can later name a different file.
- Evidence. The disk double changes the file number behind the temporary path. The open handle still describes the old file.
- Rule. Compare the device and file number before cleanup. Report the failure and leave an unfamiliar entry alone.

## Short reads

- Trap. A length-limited read can hide growth during a read.
- Evidence. A disk double appends three bytes after reporting the initial length.
- Rule. Allow one extra byte and reject a result of a different length.

## Different names for one file

- Trap. Unequal paths can identify a single file.
- Evidence. A second entry with the same device and file number must stop a read or replacement. A matching number on another device must pass. The entries can also become aliases after staging.
- Rule. Compare both identity fields before opening the source and again before returning or publishing it.

## Synchronization cost

- Trap. A full synchronization after every file can dominate a multi-file fix.
- Evidence. A 64-file macOS rewrite spent much longer waiting for file synchronization than checking the same declarations. Synchronous writes followed by a shared flush reduced the time. An injected flush failure prevented every rename in the group.
- Rule. Require synchronous staging on one device. Complete the full flush before publishing any replacement. Keep other adapters on the per-file path.

## Worker startup

- Trap. Losing a worker can omit files. Repeating a whole group can prepare the same file twice.
- Evidence. A test rejects alternate worker starts. Completed slots still hold their original results. Only the unstarted ranges need work.
- Rule. Give each worker separate slots. Join all workers before filling any empty slots.

## File descriptor limits

- Trap. A fixed limit of 64 replacements needs 128 open files in addition to existing process handles.
- Evidence. A 65-file rewrite failed under a limit of 64 descriptors. Counting available pairs before staging let the same workload finish at limits from 5 to 256.
- Rule. Bound the group by available pairs. Release all probe handles before staging. Use individual writes when only one pair fits.

## Larger workspaces

- Trap. Finishing a group after every 64 files repeats the slowest operation across a large workspace.
- Evidence. In a flat layout with 256 changed files, raising the limit from 64 to 256 reduced the median time. A limit of 512 gave little benefit across the larger layouts.
- Rule. Use up to 256 file pairs. Bound the estimate by the number of paths and keep the byte budget independent.

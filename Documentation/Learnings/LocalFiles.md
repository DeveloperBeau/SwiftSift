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

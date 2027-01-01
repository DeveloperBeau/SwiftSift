# Fix

## Failed publication

- Trap. Reporting the corrected diagnostics after a rejected write makes them point to a revision that never reached disk.
- Evidence. A writer double reports a stale source after the reviser has produced the new text and findings.
- Rule. Return the revised report only after a successful write or an unchanged result.

## Preparing a change

- Trap. Posting a verified revision directly to the writer can publish a later file before a pending error is reported.
- Evidence. The preparation test succeeds with a failing writer and records only a read and a revision. An invalid span still fails before publication.
- Rule. Keep verification separate from the decision to publish. Let the caller order the writes.

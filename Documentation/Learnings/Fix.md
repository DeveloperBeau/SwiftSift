# Fix

## Failed publication

- Trap. Reporting the corrected diagnostics after a rejected write makes them point to a revision that never reached disk.
- Evidence. A writer double reports a stale source after the reviser has produced the new text and findings.
- Rule. Return the revised report only after a successful write or an unchanged result.

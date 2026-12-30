# Domain

## Foreign offsets

- Trap. A span validated against one string may split a scalar in another.
- Evidence. A one-byte range fits an ASCII source and fails for an accented letter. A valid first edit did not guarantee a valid second edit.
- Rule. Validate every range against the original source before accepting its analysis.

## Unchanged bytes

- Trap. Text comparison after trimming hides line ending changes.
- Evidence. The writer double received one call for a CRLF to LF change and no call for identical input.
- Rule. Compare the actual source and replacement bytes before writing.

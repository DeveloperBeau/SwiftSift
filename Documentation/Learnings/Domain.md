# Domain

## Foreign offsets

- Trap. A span validated against one string may split a scalar in another.
- Evidence. A one-byte range fits an ASCII source and fails for an accented letter. A valid first edit did not guarantee a valid second edit.
- Rule. Validate every range against the original source before accepting its analysis.

## Unchanged bytes

- Trap. Text comparison after trimming hides line ending changes.
- Evidence. The writer double received one call for a CRLF to LF change and no call for identical input.
- Rule. Compare the actual source and replacement bytes before writing.

## Output coordinates

- Trap. An original range can fit the new file but split a different scalar.
- Evidence. An offset inside a two-byte letter in the output is a valid boundary in the original ASCII text.
- Rule. Check each report against the revision the caller will display. Validate it before allowing a write.

## Optional file protection

- Trap. An adapter can support reading a path without knowing whether it names another file.
- Evidence. In the domain test a plain reader knows only the supplied name. It has no way to identify another spelling of that name.
- Rule. A request for file separation must fail until that adapter can establish both identities.

## A deferred write

- Trap. Saving only the output loses the input that the writer must guard.
- Evidence. A verified replacement can be empty while the original still contains a byte order mark and accented text.
- Rule. Keep both byte sequences and the exact path together until publication.

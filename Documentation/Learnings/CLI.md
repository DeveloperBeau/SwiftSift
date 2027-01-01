# Command line

## Diagnostic positions

- Trap. Character counts disagree with Swift byte columns when a name contains a multibyte scalar.
- Evidence. A byte order mark followed by `let π=1` puts the assignment sign in column ten. A CRLF after the value advances one line.
- Rule. Use the exact bytes for the reported revision. Count a CRLF once.

## Batch errors

- Trap. A later clean file can hide an earlier failure when the last file determines the exit status.
- Evidence. The batch test ends with a clean file after a missing path, failed write, successful fix and duplicate import. It expects status 2.
- Rule. Preserve the highest status across files and report a fix only after publication succeeds.

## Buffered output

- Trap. A successful write can leave a message in a buffer that fails to flush.
- Evidence. A stream accepted the full warning and failed on flush. The command continued to a later edit and returned status 1.
- Rule. Flush before moving to the next file. Return status 2 on a failed write or flush.

## Errors from other revisions

- Trap. A coordinate from a verification pass can point to unrelated bytes in the original file.
- Evidence. The inspector test accepts the input and rejects a changed candidate on its second line. The candidate has no published location. A missing file after a malformed file also has no location.
- Rule. Use a new inspector for each path. Record error positions only during the first inspection.

## Configuration errors

- Trap. Printing names while parsing a profile can expose a partial selection as valid output.
- Evidence. The profile test selects a valid name followed by a misspelling. Standard output must stay empty.
- Rule. Resolve all names before writing any selection.

## Selected reports

- Trap. A lint warning can be mistaken for a failed format check.
- Evidence. The trailing newline warning returns 0. A missing final line break under the formatter returns 1. Their JSON records have different fields.
- Rule. Use the selected rule family for the record shape, stream and status. Preserve an operational failure across the batch.

## Closing an array

- Trap. Successful per-file writes do not prove that a JSON report is complete.
- Evidence. The output double accepted a finding and rejected the final flush after the closing bracket.
- Rule. Check the final flush and fail before writing the format summary if it does not succeed.

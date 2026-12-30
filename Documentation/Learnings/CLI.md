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

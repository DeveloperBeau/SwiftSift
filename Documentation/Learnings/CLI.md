# Command line

## Diagnostic positions

- Trap. Character counts disagree with Swift byte columns when a name contains a multibyte scalar.
- Evidence. A byte order mark followed by `let π=1` puts the assignment sign in column ten. A CRLF after the value advances one line.
- Rule. Use the exact bytes for the reported revision. Count a CRLF once for Xcode.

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

## Lint report coordinates

- Trap. A byte column and a UTF-16 position can refer to different characters on the same line.
- Evidence. After a byte order mark, a Greek letter, an emoji, a semicolon and a space, the Xcode column is 12. The lint JSON character is 6. After CRLF, their line numbers also differ.
- Rule. Advance over the original revision using the selected reporter's units. Reset both coordinates for each file.

## Large reports

- Trap. Writing each field separately repeats output work for every finding.
- Evidence. A four-file workload with 3,600 findings ran faster when the reporter combined complete records. An interrupted group can still leave a partial array.
- Rule. Escape the path once per file. Bound the pending bytes and stop on the first write or flush error.

## Final newline reports

- Trap. Using the reported line number as an edit position can split a line ending.
- Evidence. After one line of text and two CRLF pairs, the lint JSON warning is on line four. The editor warning is on line two.
- Rule. Use the last byte of the extra ending for lint JSON only. Keep the physical break and the edit range intact.

## A configured check

- Trap. Filtering an explicit rule by a translated list can discard a valid severity.
- Evidence. In the command test, an empty rule list and an excluded source still give a warning for a forced try. The next unconfigured run reports an error.
- Rule. Use the explicit rule and source arguments. Apply the corresponding severity for this run alone.

## A profile as a source

- Trap. A different spelling of a profile path can reach a source command.
- Evidence. The executable test gives two names the same file identity. It also makes the profile an alias after staging a replacement.
- Rule. Reject a repeated path during parsing. Require identity checks at the file boundary for all other spellings.

## Ordered workspace changes

- Trap. A second spelling of a file can read stale input while an earlier change is pending.
- Evidence. The workspace test submits two names for one identity. The second read must see the first change. A separate test closes the error stream after one replacement.
- Rule. Finish before reading a possible alias. Publish and report in input order. Abandon later changes on a reporting failure.

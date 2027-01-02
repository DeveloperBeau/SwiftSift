# Interpret diagnostics

Use the file position and rule identifier to decide what needs attention.

## Overview

### Read a warning

A warning contains the path, one-based line, one-based UTF-8 byte column, message and rule identifier.
A tab occupies one byte. A non-ASCII scalar may occupy several.
CRLF counts as one line ending.

```swift
import Foundation
import Foundation
let π=1
```

The second import reports `duplicateImports` at the start of the repeated module name.
The assignment reports `assignmentSpacing` at the start of the separator.
For this example, fixing the assignment still leaves a duplicate warning.

A repeated import in a separate conditional branch is not a duplicate in the same block.
The current check leaves conditional bodies unchanged.
It does not prove whether an import is required.

### Handle the exit code for declaration checks

| Code | Meaning | Action |
| --- | --- | --- |
| 0 | The requested check has no remaining findings | Continue |
| 1 | At least one finding remains | Review the warnings |
| 2 | Usage, analysis, file access or output failed | Treat the check as incomplete |

The highest status wins across the batch. Findings and errors use standard error.

### Read a selected check

When you pass `--rule`, the command follows the selected family's reporting convention.
The Xcode reporter is the default. Lint findings go to standard output.
Warnings return 0. Lint errors return 2. Forced casts and forced tries are errors by default.
Use <doc:Profiles> to choose a different level for a selected lint check.
Formatting differences appear as errors on standard error and return 1.
Boundary findings point to column one. Keyword and call findings use the one-based UTF-8 byte column.
A call warning points to the function name or the start of its module selector.
For `Swift::fatalError()`, the warning points to `Swift`.
A dynamic localization key or comment points to its argument.
File and analysis errors use standard error and return 2.

Add `--reporter json` to a selected check for one array on standard output.
For example, checking a single line with no ending under `lint/trailingNewline` gives this record.

```json
[
  {
    "file": "Example.swift",
    "line": 1,
    "reason": "Files should have a single trailing newline",
    "rule_id": "trailing_newline",
    "character": null,
    "severity": "Warning",
    "type": "Trailing Newline"
  }
]
```

Keyword and call records have a numeric character field and a Warning or Error severity.
The character counts UTF-16 units from one and excludes the initial byte order mark.
Lint JSON counts CR and LF separately. Xcode output and format JSON count CRLF as one line break.

For example, a line of text followed by two CRLF pairs gives a trailing newline warning.
Lint JSON points to the last LF on line four. Xcode points to the start of the extra pair on line two.
The fix removes the extra pair. A single final CRLF needs no fix.

Format records contain only the first four fields. A failing format check also prints a summary on standard error.
A clean check prints `[]`. Check the status before consuming the array.
Status 2 can mean an error finding or a failed check. Inspect standard error and the complete JSON array.
A file error or a failed output stream can leave incomplete results.
A fix accepts no reporter. Configuration warnings can still appear on standard error after a successful fix.

### Locate an error

A syntax error gives a one-based line and UTF-8 byte column in the original file.
The message may also include a zero-based byte offset from the start of the file.
A missing `#endif` points to the innermost unmatched `#if`.

For example, the second line of this file has an unterminated string.

```swift
let a=1
let b="
```

The command reports `Bad.swift:2:7: error: Unterminated string at byte 14` for a file named `Bad.swift` with LF line endings.
It leaves both lines unchanged in fix mode.
A file access error or failed edit verification identifies the file without a line or column.
Fix a file access error before retrying. Do not treat an unsupported file as clean.

### Choose compatible source

Without a selected rule, plain imports and simple `let` or `var` bindings with decimal integer, Boolean or single-line string literals are supported.
The current parser rejects many common constructs, including functions, classes and type annotations.
Limit the check to the files that you intend to validate.

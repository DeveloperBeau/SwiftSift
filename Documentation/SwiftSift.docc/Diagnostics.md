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

### Handle the exit code

| Code | Meaning | Action |
| --- | --- | --- |
| 0 | The requested check has no remaining findings | Continue |
| 1 | At least one finding remains | Review the warnings |
| 2 | Usage, analysis, file access or output failed | Treat the check as incomplete |

The highest status wins across the batch. Findings and errors use standard error.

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

Plain imports and simple `let` or `var` bindings with decimal integer, Boolean or single-line string literals are supported.
The current parser rejects many common constructs, including functions, classes and type annotations.
Limit the check to the files that you intend to validate.

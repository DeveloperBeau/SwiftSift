# Check and fix a file

Reproduce a warning, inspect the correction and confirm that a second pass leaves the source alone.

## Overview

### Start with one binding

Create a disposable file named `Example.swift`.

```swift
let limit=1
```

Run the installed binary from the folder that contains the file.

```sh
sift check -- Example.swift
```

The command returns 1. It writes the following warning to standard error and preserves the source.

```text
Example.swift:1:10: warning: Use one space on each side of the assignment sign. [assignmentSpacing]
```

### Apply a correction

```sh
sift fix -- Example.swift
sift check -- Example.swift
```

Each command now returns 0. The result is `let limit = 1`.
An unchanged fix skips publication. Verify the diff before committing.

### Supply more files

```sh
sift check -- "Shared Files/Values.swift" Sources/Flags.swift -Example.swift
```

Use the option terminator before a path that starts with a dash.
Quote paths containing spaces. The command processes the first occurrence of each exact spelling.
Choose one spelling for a file shared across targets.
The command does not expand directories or resolve two spellings to the same file.

### Protect source files

The command reads UTF-8 and checks the complete file before proposing edits.
It reparses a proposed result and verifies a second pass before publishing it.
Use writable local files in trusted directories.
Avoid concurrent editors. A lock only coordinates cooperating writers.

Each replacement uses a temporary file in the same directory.
The new file keeps ownership and Unix permissions.
It does not preserve extended attributes, access control lists or timestamps.
A later failure does not undo a successful change to a different file.

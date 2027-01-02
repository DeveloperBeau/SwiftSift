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

### Check a keyword

Select one rule at a time. The following checks only report findings.
The table shows the default levels. Use <doc:Profiles> to adjust the severity of one selected lint check.
You decide how to handle a failed cast, a thrown error or a transfer between switch cases.

| Name | Report |
| --- | --- |
| `lint/forceCast` | An error at `as!`. |
| `lint/forceTry` | An error at `try!`. |
| `lint/fallthrough` | A warning at `fallthrough`. |

```sh
sift check --rule lint/forceCast -- Example.swift
sift check --rule lint/forceTry --reporter json -- Example.swift
sift check --rule lint/fallthrough -- Example.swift
```

An error finding returns 2. A warning alone returns 0.
A fix checks that it can read and scan the file. It returns 0 without changing the source on success.
These checks use local syntax. They do not validate a complete Swift program or resolve types.
Each file can have up to 1024 nested scopes and 1024 nested conditional compilation blocks.
Each selected rule can return up to 65,536 findings for one file.

### Check a function call

Use one of these selections with `sift check --rule`. Each reports a warning by default.
A successful `fix` leaves the file unchanged. You decide how to change the call.

| Name | What to look for |
| --- | --- |
| `lint/legacyRandom` | Calls to `arc4random`, `arc4random_uniform` or `drand48`. |
| `lint/legacyUigraphicsFunction` | Calls that begin, read or end a legacy image context. |
| `lint/xctfailMessage` | `XCTFail()` or a single empty string argument. |
| `lint/fatalErrorMessage` | `fatalError()` or a single empty string argument. |
| `lint/discouragedAssert` | An unlabeled first argument of `false` in `assert`. |
| `lint/nslocalizedstringKey` | A key or comment that requires evaluation in `NSLocalizedString`. |
| `lint/nslocalizedstringRequireBundle` | A call to `NSLocalizedString` without a direct `bundle` argument. |

For example, save this line in `Labels.swift`.

```swift
let label = NSLocalizedString(key, comment: "Title of the menu")
```

```sh
sift check --rule lint/nslocalizedstringKey --reporter xcode -- Labels.swift
sift check --rule lint/nslocalizedstringRequireBundle --reporter json -- Labels.swift
```

The first command marks `key`. The second marks the function name.
For a label stored in the main bundle, the following version satisfies both checks.

```swift
let label = NSLocalizedString("menu.title", bundle: .main, comment: "Title of the menu")
```

These checks examine free function calls using local syntax.
For example, the assertion check flags `assert(false)` and `Swift::assert(false)`.
The latter uses a module selector. The warning starts at `Swift`.
The member call `Swift.assert(false)` does not match.
A local function with the same name as a library function can also match.
An argument label in a nested call belongs to that call alone.

The two message checks flag a multiline string with one empty content line.
They accept a multiline string with no content line or with a line continuation.
Use <doc:Profiles> to raise the severity for the check you select.

### Run one file boundary rule

Choose exactly one qualified name. The command runs only that check.
Only the two lint rules in this table accept a severity profile.
Put options before the paths. A check defaults to Xcode output.

| Name | Correction |
| --- | --- |
| `lint/leadingWhitespace` | Remove leading spaces, tabs and line endings after a byte order mark. Keep a lone LF. |
| `lint/trailingNewline` | Add LF to nonempty content or keep the first of several final line endings. |
| `format/linebreakAtEndOfFile` | Append the prevailing ending when content lacks one. Ignore spaces and tabs after a line ending. |
| `format/linebreaks` | Convert CR and CRLF to LF throughout the file, including multiline strings and comments. |

For example, start with a fresh file that contains a function and has no last line break.

```sh
printf 'func refresh() {}' > Example.swift
sift check --rule lint/trailingNewline -- Example.swift
sift check --rule lint/trailingNewline --reporter json -- Example.swift
sift fix --rule lint/trailingNewline -- Example.swift
sift check --rule lint/trailingNewline --reporter json -- Example.swift
```

Both checks before the fix return 0 with a warning. The final check prints an empty array.
A formatter check returns 1 when it proposes a change. See <doc:Diagnostics> for the streams and statuses.
The fix is quiet on success. It leaves unrelated spacing and imports unchanged.

These rules require a complete lexical scan. They can check declarations outside the default parser's subset.
Selected checks recognize backtick names, string interpolation, multiline continuations and simple bare regex literals separated from the previous token.
Selected checks also accept hash-delimited patterns such as `#/a/b/#` and `##/a/#b/##`.
Apparent keywords and directive markers inside the pattern are data.
A multiline pattern needs a closing delimiter on its own line.
The scan does not validate the entire Swift or regex grammar.
A slash attached to a keyword can change which expressions the syntax check sees.
For example, `return/try! value/` produces no forced attempt report.
Use a space before a bare regex or use hash delimiters to make the boundary clear.
A quote in a compact pattern can still stop the scan.
For division after a cast, use matching spaces around the slash, as in `value as! Int / count`.
A slash attached only to the type can hide later diagnostics in the same expression.
This also applies to a function type such as `(Int) async throws -> Int`.
The check distinguishes a loop sequence after `in` from a statement after a closure signature.
Fix syntax errors before relying on the list of findings.
Inside a string interpolation you can pass a slash operator to a call such as `reduce(1, /)`.
An unresolved slash or an ambiguous directive stops processing that file.
A comment containing the selected family's directive marker returns an error, even inside an interpolation.
The same marker in ordinary string text is data.
An interpolation can nest up to 32 levels. Each expression can contain up to 1024 nested delimiters.
Keyword and call checks also limit pending statement and expression headers to 1024.
Call checks can save up to 1024 argument lists while distinguishing generic types from comparisons.
A possible bare regex before that marker also stops the check. This can include division without spaces.
The boundary corrections preserve the byte order mark and treat a CRLF pair as one ending.
A reference tool may remove additional bytes on these inputs.

### Supply more files

```sh
sift check -- "Shared Files/Values.swift" Sources/Flags.swift -Example.swift
```

Use the option terminator before a path that starts with a dash.
Quote paths containing spaces. The command processes the first occurrence of each exact spelling.
Choose one spelling for a file shared across targets.
The command does not expand directories or resolve two spellings to the same file.

### Fix a workspace

Pass the source files from all targets in one invocation.

```sh
sift fix -- "App/Sources/Flags.swift" "Shared Files/Values.swift" Tests/Inputs.swift
```

On macOS, Sift can prepare independent replacements together.
A group holds up to 256 changed files on one device.
Sift uses smaller groups or individual writes when file handles are scarce.
It uses a 4 MiB budget for the paths and the original and revised text.
One file larger than that budget runs alone.
This limit does not include the working memory needed to check a file.

Sift publishes changes one file at a time in argument order.
If synchronization fails for a whole group, none of its pending changes reach the original files.
An error in one file can still leave successful changes to other files.
Check the exit status and review the diff before committing.
Read-only checks do not create temporary files.

### Protect source files

The command reads UTF-8 and checks the complete file before proposing edits.
It checks a proposed result again before publishing it.
Use writable local files in trusted directories.
Avoid concurrent editors. A lock only coordinates cooperating writers.

Each replacement uses a temporary file in the same directory.
The new file keeps ownership and Unix permissions.
It does not preserve extended attributes, access control lists or timestamps.
A later failure does not undo a successful change to a different file.

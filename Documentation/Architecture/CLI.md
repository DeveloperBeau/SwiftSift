# Command line

CLI is the composition root. It builds the local reader and writer, Swift inspector, edit verifier and both jobs. The binary passes arguments, locked output streams and file adapters to the same run function the tests use. Files, arguments and streams can all come from doubles.

## Command register

| Arguments | Operation |
| --- | --- |
| `check [--] <file>...` | Report findings in the original source. Never write. |
| `fix [--] <file>...` | Publish verified changes and report remaining findings in the result. |
| `rules [--config <file>]` | List native rule selections and shared preferences without checking source files. |
| `-h` or `--help` | Print usage to standard output. |
| `--version` | Print the program name and package version to standard output. |

Supply at least one explicit path to check or fix. The optional marker has to be the first argument after the command. It makes every later argument a path, including a second marker. A dash at the start of a path requires the marker. Input must be UTF-8. Empty paths and control characters fail before any read. Sift keeps the first occurrence of each distinct spelling. It does not normalize paths, expand directories or identify aliases.

## Rule lists

The rules command accepts no source paths. With no option it reads no files.
The config option requires one explicit UTF-8 path that does not start with a dash.
The command reads that profile through SourceReading and passes its text to [Preferences](Preferences.md).
It prints one family and name per line in lint, analyze and format order.
Preference lines follow the selected names. Output is flushed before success.
Tests interleave a missing profile, a valid mixed selection, an unknown name and the valid selection again.

## Data flow

1. Parse the whole argument list. A usage error stops before any file operations.
2. Process paths in order. [Check](Check.md) receives a reader and the Swift inspector. The inspector runs [Lexer](Lexer.md), [Parser](Parser.md) and [Rules](Rules.md) on one source. [Fix](Fix.md) receives the reader, a verifier backed by [EditSafety](EditSafety.md) and the writer. [LocalFiles](LocalFiles.md) controls publication.
3. Print findings and errors to standard error. Warnings carry a path, line, column, message and rule ID. Lines and UTF-8 byte columns start at one. CR, LF and CRLF each end one line. Tabs count as one byte. A byte order mark counts as three. The reporter advances through ordered findings once per file.
4. Preserve the highest status. Continue with independent files after a file error. Flush each file report before processing another path. Stop on a write or flush error from the output stream. A later error cannot roll back earlier writes.

| Exit status | Meaning |
| --- | --- |
| 0 | No remaining findings, a successful rule list, help or version |
| 1 | At least one remaining finding and no errors |
| 2 | Invalid usage or configuration, a file or analysis error, failed publication or failed output |

Each path gets its own SwiftInspector. Its first inspection records a scanner or parser error location for the input. The inspector keeps the location locally because both job interfaces return error text. A candidate failure cannot set it. Position uses the same byte counting for errors and warnings. File access and publication errors have no source position.

## Tests

Behavior tests reject invalid encodings, control characters, bad commands and invalid paths before reading. Flow tests run the actual inspector, planner and jobs with memory-backed files. They check captured streams, statuses, original and revised bytes, repeated paths, failed writes and call order. Generated sources vary Unicode names, tabs, line endings and conditional regions. Closed and buffered streams verify that later files stay untouched after an output failure. Binary tests pass arguments through both file adapters to an in-memory directory. They interleave a check, a fix and repeat calls. They exercise malformed bytes, a late source change and cleanup after a failed rename.

Tests interleave located errors, missing files, clean controls and warnings. They check split CRLF, invalid UTF-8 boundaries and the first rejected nesting level.

The boundary flow test composes the lexer, library boundary checks and verifier with an in-memory inspector.
It checks original and revised bytes, repeat calls and scan failures. It does not add a command.

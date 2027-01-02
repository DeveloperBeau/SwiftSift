# Command line

CLI is the composition root. It builds the local reader and writer, Swift inspector, edit verifier and both jobs. The binary passes arguments, locked output streams and file adapters to the same run function the tests use. Files, arguments and streams can all come from doubles.

## Command register

| Arguments | Operation |
| --- | --- |
| `check [--] <file>...` | Report findings in the original source. Never write. |
| `fix [--] <file>...` | Publish verified changes and report remaining findings in the result. |
| `check --rule <name> [--config <file>] [--reporter xcode\|json] [--] <file>...` | Run one supported rule. |
| `fix --rule <name> [--config <file>] [--] <file>...` | Apply that rule or validate the input for a read-only rule. |
| `rules [--config <file>]` | List native rule selections and shared preferences without checking source files. |
| `-h` or `--help` | Print usage to standard output. |
| `--version` | Print the program name and package version to standard output. |

Supply at least one explicit path to check or fix. The optional marker must follow any options and precede all paths. It makes every later argument a path, including a second marker. A dash at the start of a path requires the marker. Input must be UTF-8. Empty paths and control characters fail before any read. Sift keeps the first occurrence of each distinct spelling. It does not expand directories or merge source aliases.

## Rule lists

The rules command accepts no source paths. With no option it reads no files.
The config option requires one explicit UTF-8 path that does not start with a dash.
The command reads that profile through SourceReading and passes its text to [Preferences](Preferences.md).
It prints one family and name per line in lint, analyze and format order.
Preference lines follow the selected names. Output is flushed before success.
Tests interleave a missing profile, a valid mixed selection, an unknown name and the valid selection again.

## Selected checks

Pass one qualified name from the [rule register](Rules.md) before the paths.
The optional reporter can precede or follow the rule option in check mode.
A duplicate flag, invalid name or unsupported reporter fails before source access.
The command does not combine an explicit selection with declaration checks.

An explicit lint rule accepts one native profile. The command loads it once before reading sources.
The rule and the paths come from the arguments. Lists and exclusions do not filter these paths.
The supported lint checks use simple severity settings. Each absent level inherits its default.
An invalid level warns once per supported rule, in diagnostic rule order then boundary rule order.
The command uses the default for that entry. A failed warning stream stops the run.
The severity check skips unknown keys, unavailable checks and other tables.
Shared style validation still applies. The rules listing prints no severity warnings.
A read or schema error stops before opening the JSON array.

The argument parser rejects matching paths even with extra slashes or current directory components.
It preserves parent components because they can cross symbolic links.
ProfileSources asks the reader and writer to exclude the profile path for each source.
[LocalFiles](LocalFiles.md) compares file identities. An alias discovered here is a file error.
Earlier files can already have changed. A later independent file can still run.
The reader and writer must support the separate file operations when a profile is present.

The tests cover reordered flags, invalid severities, missing or malformed profiles and repeated invocation.
The executable tests check unreadable profiles, invalid UTF-8, aliases and a late alias during replacement.
Batch tests trace each protected read and write. They reject an unprotected retry after a failure.

SwiftInspector uses scanForRules for each selected check and for its candidate revision.
This scan exposes comments in interpolations and preserves backtick names.
Declaration checks keep the original scan method.
Only a boundary fix requests a boundary revision from Verifier.
A read-only fix runs CheckJob and discards findings. Failed reads or scans still fail the command.
The scanner can accept declarations outside the parser subset. Only a complete scan can produce a report.

The default reporter for one rule is xcode. Boundary checks use column one. Keyword and call checks report the one-based UTF-8 byte column.
A CRLF counts as one line break for Xcode.
Lint findings use standard output. Warnings return 0 and errors return 2. Format errors use standard error and return 1.
An empty check returns 0. A successful fix returns 0 without output.
Operational errors still use standard error and return 2.

The JSON reporter writes one array to standard output, with ordered records across paths.
Each record has file, line, reason and rule_id. Lint records add character, severity and type. Boundary findings have a null character.
Keyword and call records count one-based UTF-16 units and ignore an initial byte order mark.
Lint JSON counts CR and LF separately. A missing final newline points to the end of the file.
For repeated final line breaks, this reporter counts up to the last CR or LF byte.
The Xcode reporter and format JSON keep CRLF together. Corrections always use complete endings.
A format difference returns 1 and prints one failure summary to standard error.
A file error takes priority. Other successful checks can still contribute rows to the array.
The reporter escapes the JSON file path once per file. It groups JSON records and Xcode lint lines into writes.
It writes a group when it reaches 16 KiB, after finishing the current record. It flushes the rest before another path.
A failed output stream stops the run. Discard partial reports.
A complete error report can also return 2. Check the error stream and the full array before consuming the results.

The tests cover option order, partial writes, failed flushes, string escaping, multi-file order and generated line runs.
They check the exact group limit and failures partway through a large report.
Call report tests check both reporters, severity overrides, nested calls and repeated paths.
A failed source contributes no partial findings. A later source still runs.
Line report tests combine five mixed endings with a rejected file, a clean control and a missing final break.
The executable tests check one guarded replacement, source drift, failed publication and repeat calls.

## Declaration checks

1. Parse the whole argument list. A usage error stops before any file operations.
2. Process paths in order. [Check](Check.md) receives a reader and the Swift inspector. The inspector runs [Lexer](Lexer.md), [Parser](Parser.md) and [Rules](Rules.md) on one source. [Fix](Fix.md) receives the reader, a verifier backed by [EditSafety](EditSafety.md) and the writer. [LocalFiles](LocalFiles.md) controls publication.
3. Print findings and errors to standard error. Warnings carry a path, line, column, message and rule ID. Lines and UTF-8 byte columns start at one. CR, LF and CRLF each end one line. Tabs count as one byte. A byte order mark counts as three. The reporter advances through ordered findings once per file.
4. Preserve the highest status. Continue with independent files after a file error. Flush each file report before continuing. Stop on a write or flush error from the output stream. A later error cannot roll back earlier writes.

| Exit status | Meaning |
| --- | --- |
| 0 | No remaining findings, a successful rule list, help or version |
| 1 | At least one remaining finding and no errors |
| 2 | Invalid usage or configuration, a file or analysis error, failed publication or failed output |

Each path gets its own SwiftInspector. Its first inspection records a scanner or parser error location for the input. The inspector keeps the location locally because both job interfaces return error text. A candidate failure cannot set it. Position uses the same byte counting for errors and warnings. File access and publication errors have no source position.

## Workspace fixes

The executable requests grouped writes from [LocalFiles](LocalFiles.md).
Only a fix with more than one distinct path and an editable rule or the default checks can start a group.
A writer can decline. The command then publishes each verified result immediately.

The command checks files in argument order. It queues changed revisions with no remaining findings.
A device change, possible alias, full group or invalid entry ends the group before the next read.
A verified revision that would exceed the remaining byte budget starts a new group.
An unchanged revision needs no write.

Finish pending changes before reporting a file error or publishing a revision with findings.
Stop publication if a report fails. A later file may already have a temporary file.
The writer discards all remaining stages and releases their locks.
A read-only fix never starts a group.

## Tests

Behavior tests reject invalid encodings, control characters, bad commands and invalid paths before reading. Flow tests run the actual inspector, planner and jobs with memory-backed files. They check captured streams, statuses, original and revised bytes, repeated paths, failed writes and call order. Generated sources vary Unicode names, tabs, line endings and conditional regions. Closed and buffered streams verify that later files stay untouched after an output failure. Binary tests pass arguments through both file adapters to an in-memory directory. They interleave a check, a fix and repeat calls. They exercise malformed bytes, a late source change and cleanup after a failed rename.

Tests interleave located errors, missing files, clean controls and warnings. They check split CRLF, invalid UTF-8 boundaries and the first rejected nesting level.

The boundary flow test composes the lexer, library boundary checks and verifier with an in-memory inspector.
It checks original and revised bytes, repeat calls and scan failures. This test exercises the library separately from argument parsing.

Workspace tests vary file counts and byte limits independently.
They exercise aliases, protected profiles, locks, changing bytes, failed synchronization and closed streams.
They check the ordered reports, final bytes, flush counts and handles left open.

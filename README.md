# SwiftSift

One command to format Swift and catch mistakes. One configuration for local development and CI.

**Status** — Design stage. The commands below describe the proposed interface.

```sh
sift check Sources Tests   # Report formatting differences and lint findings without writing
sift fix Sources Tests     # Apply safe fixes and formatting, then report remaining findings
```

## Rust engine

SwiftSift will ship as a standalone Rust executable with a reusable Rust library. We plan to build our own lossless Swift lexer and parser, without Tree-sitter. Syntax-only checks will run without a Swift toolchain. Semantic rules will use [SourceKit](https://github.com/swiftlang/swift/tree/main/tools/SourceKit) from the selected Swift toolchain and the project’s build context. The [dependency policy](docs/dependencies.md) keeps v0.1 free of external Rust crates and lists approved libraries for later releases.

## Choose when to run SwiftSift

Installing the CLI will leave projects and Git hooks untouched. Each integration is optional and will use the same engine and configuration.

| When | Integration | Scope |
| --- | --- | --- |
| On demand | CLI or SwiftPM command plugin | Selected files or targets |
| During a build | SwiftPM build tool plugin or Xcode Run Script phase | Participating targets |
| Once per workspace build | Shared Xcode scheme with an aggregate target | Explicit source roots across projects |
| Before committing | Git pre-commit hook | Staged Swift content |
| Before pushing | Git pre-push hook | Swift files in outgoing revisions |
| In CI | Standalone CLI | Selected paths or the whole repository |

Checks will be read-only. Developers can choose whether findings warn or block a build or Git operation. Only an explicit fix command will edit source files.

See the [engine and integration plan](docs/design.md) for implementation stages and safety checks.

## How rules stay in sync

When a formatter wraps a long line, the linter should agree with the result. SwiftSift will give each style decision one owner. For example, the line-width rule will ask the formatter where it can break a line. A long URL inside a string literal can still produce a diagnostic, but the fixer must leave the literal intact.

Both commands will use the same Swift syntax tree, configuration and edit planner. The planner will apply safe lint fixes before formatting, reparse the result and check it again. If another pass would change the file, SwiftSift will report the conflicting rules and leave the original untouched.

## Version 1.0 release criteria

Full [SwiftLint and SwiftFormat parity](docs/parity.md) is required for v1. This includes analyzer rules, configuration, fixes, reporting and developer workflows. The [rule inventory](docs/rules.csv) tracks each upstream entry separately. All entries are pending.

## v0.1 — Prove edits are safe

- Build the Rust library and CLI with a lossless lexer and initial parser for imports and simple declarations.
- Start with spacing around assignments and a read-only check for duplicate imports.
- Test both commands on the same fixtures, including comments, strings and conditional compilation.
- Require a second fix run to produce zero edits. Check mode must report every pending edit without changing files.

## Development

`release` is the default branch. Day-to-day work goes through pull requests into `develop`. Releases go through a pull request from `develop` into `release`.

While the project takes shape, only @DeveloperBeau opens and merges pull requests. Feedback is welcome through [issues](https://github.com/DeveloperBeau/SwiftSift/issues).

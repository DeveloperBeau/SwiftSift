# SwiftSift

One command to format Swift and catch mistakes. One configuration for local development and CI.

**Status** — Design stage. The commands below describe the proposed interface.

```sh
sift check Sources Tests   # Report formatting differences and lint findings without writing
sift fix Sources Tests     # Apply safe fixes and formatting, then report remaining findings
```

## How rules stay in sync

When a formatter wraps a long line, the linter should agree with the result. SwiftSift will give each style decision one owner. For example, the line-width rule will ask the formatter where it can break a line. A long URL inside a string literal can still produce a diagnostic, but the fixer must leave the literal intact.

Both commands will use the same Swift syntax tree, configuration and edit planner. The planner will apply safe lint fixes before formatting, reparse the result and check it again. If another pass would change the file, SwiftSift will report the conflicting rules and leave the original untouched.

## First milestone

- Build a Swift package with a command-line executable and a reusable library.
- Start with spacing around assignments and a check for duplicate imports.
- Test both commands on the same fixtures, including comments, strings and conditional compilation.
- Require a second fix run to produce zero edits. Check mode must report every pending edit without changing files.

## Development

`release` is the default branch. Day-to-day work goes through pull requests into `develop`. Releases go through a pull request from `develop` into `release`.

While the project takes shape, only @DeveloperBeau opens and merges pull requests. Feedback is welcome through [issues](https://github.com/DeveloperBeau/SwiftSift/issues).

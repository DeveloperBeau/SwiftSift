# SwiftSift design

The [v1 parity requirements](parity.md) apply across all stages. This is a proposal. The CLI, parser and integrations are still to be built.

## 1. Build a lossless Swift parser in Rust

Keep the original source buffer. Record byte ranges for every token, including whitespace, comments and unexpected input. The first test for every fixture is that printing its unedited syntax tree reproduces the file byte for byte.

Start with imports and simple declarations. Grow the grammar to cover expressions, operators, generics, closures, attributes, macros and conditional compilation. Give raw strings, interpolation, nested comments, regex literals and Swift's whitespace-sensitive operators dedicated fixtures. If the parser cannot establish a safe boundary, skip edits for that file and explain why. Never turn an unsupported construct into a clean check.

Use the Swift compiler in development tests to compare parse acceptance before and after fixes. Include valid and malformed examples across supported Swift versions. A successful parse alone cannot prove semantic equivalence. Provide a compiler-backed analysis path for semantic rules before v1. If required build information is missing, report incomplete analysis and fail the requested check.

### Follow upstream Swift

Use the [Swift language reference](https://github.com/swiftlang/swift-book/tree/main/TSPL.docc/ReferenceManual) for grammar and the matching released [SwiftParser](https://github.com/swiftlang/swift-syntax/tree/main/Sources/SwiftParser) for implementation details. Use [SwiftParser tests](https://github.com/swiftlang/swift-syntax/tree/main/Tests/SwiftParserTest) and [compiler parsing tests](https://github.com/swiftlang/swift/tree/main/test/Parse) to identify edge cases. Keep these references in development tooling so syntax-only checks work without installing Swift.

For each supported release, record the toolchain version, language mode, feature flags and upstream revisions. Compare token boundaries, syntax structure and error recovery against that version of SwiftParser. Compare acceptance against the matching compiler in parse-only mode. Reduce discrepancies to regression fixtures with upstream links. If the references disagree, document the difference and withhold affected fixes until it is understood.

On each Swift release, review parser and test changes since the last pinned revision and run the compatibility suite before claiming support. Track [Swift Evolution proposals](https://github.com/swiftlang/swift-evolution/tree/main/proposals) and upstream snapshots separately for early warning. Enable new syntax by default only when supported by the selected language mode and toolchain. Preserve applicable licenses and attribution for any imported fixtures.

## 2. Share one analysis pipeline

Parse each source revision once. Run lint rules and formatting against the same tree. Track each candidate edit by rule and byte range. Reject conflicting edits, reparse changed text and verify that a second fix produces no changes before writing. Test that a duplicate import in a separate conditional branch survives and that spacing edits preserve operator meaning.

Expose the same diagnostics to every caller, including the path, line, column, severity, rule identifier and message. Support an explicit configuration path so different working directories can share a policy. Keep failure to run distinct from ordinary findings, even in warning mode.

### SourceKit for semantic analysis

Use the Swift project's [SourceKit](https://github.com/swiftlang/swift/tree/main/tools/SourceKit) through its [sourcekitd C interface](https://github.com/swiftlang/swift/blob/main/tools/SourceKit/tools/sourcekitd/include/sourcekitd/sourcekitd.h). Keep the Rust bindings small and isolated. Load the library from the selected toolchain only when enabled rules need it. Keep the Rust parser responsible for source preservation and edits.

Pass the target's real compiler arguments and source revision to SourceKit. Keep results separate across targets, SDKs and build configurations. Discard stale results after edits. Test a file shared by targets with different conditional compilation flags, a missing library and a failed request. Syntax-only runs must still work without SourceKit. Requested semantic checks must explain missing prerequisites and return a failure if incomplete.

## 3. Add opt-in integrations

### Swift Package Manager

Package the Rust executable in a versioned SwiftPM artifact bundle with checksums and variants for supported build hosts. Keep the Swift adapters small. A command plugin runs on demand and requests package write permission for fixes. A separate build tool plugin checks only targets that opt in. Declare Swift inputs and configuration as dependencies and write any build stamps in the plugin work directory. Verify that changing configuration invalidates cached checks.

### Xcode projects and workspaces

Offer a target Run Script phase for projects that use a local or pinned executable. Let developers place it before compilation for early feedback or after compilation for a later check. Declare inputs using file lists, account for script sandboxing and emit Xcode diagnostics that navigate to the source location.

For a workspace, include one aggregate check target in a shared scheme and list source roots explicitly. Use target dependencies when checks must finish before compilation. Avoid enabling both workspace and target checks for the same files. Test a workspace with two projects sharing a source directory and confirm each file is checked once.

### Git and CI

Provide hook examples that can be called from existing hooks. Never overwrite a hook or change Git configuration during installation. Pre-commit reads staged blobs from the index and preserves partially staged changes. Pre-push reads the revisions supplied by Git and checks outgoing content independently of the current checkout. Test renames, deletions, paths containing spaces and multiple pushed refs.

CI runs the same pinned executable in check mode. Start with a clean checkout and confirm the working tree stays clean on success and failure.

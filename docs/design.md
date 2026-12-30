# SwiftSift design

This is a proposal. The CLI, parser and integrations are still to be built.

## 1. Build a lossless Swift parser in Rust

Keep the original source buffer. Record byte ranges for every token, including whitespace, comments and unexpected input. The first test for every fixture is that printing its unedited syntax tree reproduces the file byte for byte.

Start with imports and simple declarations. Grow the grammar to cover expressions, operators, generics, closures, attributes, macros and conditional compilation. Give raw strings, interpolation, nested comments, regex literals and Swift's whitespace-sensitive operators dedicated fixtures. If the parser cannot establish a safe boundary, skip edits for that file and explain why. Never turn an unsupported construct into a clean check.

Use the Swift compiler in development tests to compare parse acceptance before and after fixes. Include valid and malformed examples across supported Swift versions. A successful parse alone cannot prove semantic equivalence. Rules that need type information must stay disabled until they have a reliable source of it.

## 2. Share one analysis pipeline

Parse each source revision once. Run lint rules and formatting against the same tree. Track each candidate edit by rule and byte range. Reject conflicting edits, reparse changed text and verify that a second fix produces no changes before writing. Test that a duplicate import in a separate conditional branch survives and that spacing edits preserve operator meaning.

Expose the same diagnostics to every caller, including the path, line, column, severity, rule identifier and message. Support an explicit configuration path so different working directories can share a policy. Keep failure to run distinct from ordinary findings, even in warning mode.

## 3. Add opt-in integrations

### Swift Package Manager

Package the Rust executable in a versioned SwiftPM artifact bundle with checksums and variants for supported build hosts. Keep the Swift adapters small. A command plugin runs on demand and requests package write permission for fixes. A separate build tool plugin checks only targets that opt in. Declare Swift inputs and configuration as dependencies and write any build stamps in the plugin work directory. Verify that changing configuration invalidates cached checks.

### Xcode projects and workspaces

Offer a target Run Script phase for projects that use a local or pinned executable. Let developers place it before compilation for early feedback or after compilation for a later check. Declare inputs using file lists, account for script sandboxing and emit Xcode diagnostics that navigate to the source location.

For a workspace, include one aggregate check target in a shared scheme and list source roots explicitly. Use target dependencies when checks must finish before compilation. Avoid enabling both workspace and target checks for the same files. Test a workspace with two projects sharing a source directory and confirm each file is checked once.

### Git and CI

Provide hook examples that can be called from existing hooks. Never overwrite a hook or change Git configuration during installation. Pre-commit reads staged blobs from the index and preserves partially staged changes. Pre-push reads the revisions supplied by Git and checks outgoing content independently of the current checkout. Test renames, deletions, paths containing spaces and multiple pushed refs.

CI runs the same pinned executable in check mode. Start with a clean checkout and confirm the working tree stays clean on success and failure.

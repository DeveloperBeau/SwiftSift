# SwiftSift

SwiftSift checks and fixes a small subset of Swift in explicit UTF-8 files.
The `sift` command runs locally. It needs no separate Swift linter or formatter.
This early version has two rules. It does not provide full Swift syntax coverage or read configuration files.

## Run locally

Build with a current stable Rust toolchain on macOS. Use a disposable copy of a file when trying `fix`.
Save this example as `Example.swift` in the current directory.

```swift
import Foundation
import Foundation
let count=1
```

Run these commands from the repository root.

```sh
cargo build --locked --offline --release --bin sift
./target/release/sift --help
./target/release/sift check Example.swift
./target/release/sift fix Example.swift
```

`check` reports the repeated import and spacing without writing.
`fix` changes the last line to `let count = 1`. It leaves both imports in place and still reports the duplicate.
A second `fix` skips the write. Remove the repeated import to get a clean check.

## Scope and safety

- Supply one or more file paths. Use `sift check -- -Example.swift` for a leading dash.
- The [rule register](Documentation/Architecture/Rules.md) covers simple assignments and repeated plain imports in unconditional code.
- The [parser](Documentation/Architecture/Parser.md) accepts a limited set of top-level declarations. An unsupported file produces an error and receives no edits. Conditional bodies are checked for supported syntax and left unchanged.
- Use trusted local directories. Avoid concurrent editors. Read the [file replacement limits](Documentation/Architecture/LocalFiles.md) before editing files with extended metadata or access control lists.
- Each file is independent. One file can change even when another fails.

[Command details](Documentation/Architecture/CLI.md) cover options, diagnostics and file order.
Exit status 0 means clean, 1 means findings remain and 2 means at least one error.
Findings and errors go to standard error.

## License

SwiftSift is available under the [MIT license](LICENSE).

## Contributing

Read [the project standards](standards.md) first.
The [architecture index](Documentation/Architecture/README.md) describes each Rust module, including the source contracts and development tools.
The [learnings index](Documentation/Learnings/README.md) records known pitfalls.

To check the repository, run the following commands from its root with Rust and Cargo installed.

```sh
cd Tools/Policy
cargo run --offline --locked
```

The checker reports the first violation and exits with status 1.
It prints `Policy passed` on success.
Run the full verification sequence in the standards before committing.

## Examples

[RuleLab](Examples/README.md) contains triggering Swift inputs and clean controls for 425 pinned rule entries.
Run the offline checks with `swift test --package-path Examples/RuleLab` and `swift run --package-path Examples/RuleLab RuleLab verify`.

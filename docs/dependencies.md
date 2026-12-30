# Dependency policy

Start v0.1 with the Rust standard library and SwiftSift workspace crates only. Keep the initial CLI small enough to handle explicit file paths and the two safety checks without a runtime or configuration parser.

## Approved libraries

Official Apple and Swiftlang projects such as SourceKit are permitted. The following external Rust crates are approved for use when needed. Enable only the features the project uses.

| Crate | Use | Ownership plan |
| --- | --- | --- |
| `tokio` | Asynchronous I/O when a workflow needs it | Approved long term |
| `serde` | Serialization and deserialization | Approved long term |
| `toml` | Read SwiftSift configuration | Replace after v1 |
| `clap` | Parse CLI arguments and generate help | Replace after v1 |

Approval applies to the named crates. Before adding or updating a dependency, review the resolved dependency tree, including build and development dependencies. List any additional unapproved third-party crates for DeveloperBeau to approve before merging. Keep the lockfile in version control once the executable exists.

## Local crates

Build the remaining functionality in the SwiftSift workspace. Create crates as their first use cases arrive.

- `sift_lexer`, `sift_syntax` and `sift_parser` own Swift source representation and parsing.
- `sift_formatter`, `sift_linter`, `sift_diagnostics` and `sift_core` own rules, findings and safe edit coordination.
- `sift_sourcekit` owns dynamic loading and bindings to the official SourceKit interface.
- `sift_workspace` owns file discovery, ignore patterns and project selection.
- `sift_config` owns configuration, including a local reader for SwiftLint YAML compatibility.
- `sift_cli` owns the command interface.

Use libloading, ignore and yaml-rust2 as design references. Implement the behavior locally and validate it against the supported platforms and upstream project fixtures.

## After v1

Keep `clap` types inside `sift_cli` and `toml` types inside `sift_config`. Convert inputs to SwiftSift-owned command and configuration types before invoking the engine.

Capture v1 behavior in fixtures for flags, help, exit codes, configuration values, defaults and errors. Replace each adapter independently with a local implementation. Run the same fixtures against both implementations before removing the dependency. Preserve existing commands and TOML files through the transition.

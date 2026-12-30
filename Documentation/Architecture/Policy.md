# Policy

The Policy binary checks Rust dependency directions and declaration spelling without external crates. Run the five commands in standards.md. Its only dependency is [RustSyntax](RustSyntax.md). Both packages are development tools.

1. The entry point collects regular file paths below the repository root. It excludes Git metadata and the build output of the root workspace and registered modules. It rejects symbolic links outside those exclusions.
2. Policy matches files to the package register and passes each manifest to Architecture. The register distinguishes domain interfaces from domain logic. Each adapter lists the interfaces it implements.
3. Architecture accepts the registered package and explicit direct path dependencies. A dependency line uses the form `Values = { path = "../Values" }` for sibling packages at the root. Unknown tables, alternate paths and dependency aliases fail closed.
4. For fewer than 32 sources the checker runs serially. Larger packages use up to eight scoped workers. Each worker reads one file at a time and retains only dependency references. The checker processes worker results in path order.
5. RustSyntax emits declaration and path events. Naming validates declaration spelling. Architecture checks import roots, re-exports and qualified references to registered crates. After the Rust checks, Documentation reads the public pages in path order. The binary prints the first failure and exits with status 1. Success returns 0.

The checker covers direct declarations and simple bindings. It does not expand macros, infer roles, resolve Rust names or validate every destructuring pattern. Review those cases separately. Trait implementations defer method and associated constant names to their trait declarations. Review module spelling, generic type parameter names and complex closure patterns manually. The checker records module names for import resolution. It checks simple local bindings with or without a type or initializer and the first simple parameter of a closure. Review subsequent closure parameters manually. Also review closures with attributes, static closures and closures with explicit lifetime binders. The checker enforces names for const generic parameters. Inspect path attributes separately because the checker does not resolve source files included from another package. Uppercase constructor patterns require manual review. The interface prefix heuristic exempts IDs and the IPv4 and IPv6 prefixes. Other ambiguous acronyms may be flagged. Review those findings manually. Use one explicit root per import. Keep test code free of undeclared dependencies. Cargo and Clippy still check compilation.

## Command target

Only the CLI composition package may declare an explicit binary. It disables automatic binary discovery with `autobins = false` in the package table. The single `[[bin]]` table has two lines in order. They set `name = "sift"` and `path = "src/main.rs"`. Blank lines and full-line comments are ignored. Tests vary the name, path, ring and package, repeat fields and try to hide dependencies in the table.

## Workspace

The root Cargo.toml lists product folders as members and excludes both development tools. The checker requires four lines in order. They contain the workspace heading, resolver version 3, members and exclusions. Both lists follow registration order. The checker accepts LF and CRLF. Each tool still has an independent lockfile.

## Documentation

The checker requires the root README, the standards and both documentation indexes. It reads the two root pages and Markdown under Documentation once each. It stops at the first error. It keeps the file list and one page with its resolved targets in memory.

Each index must link to a page for every registered module in its own folder. The acronym register below must contain exactly the uppercase forms from Naming. The checker reads uppercase words of two or more letters up to the next heading.

Use single-line inline Markdown links. The checker treats each closing bracket followed by an opening parenthesis as a link, including in examples. It resolves dot segments from the page directory and checks file names with exact case. It rejects missing files, hidden targets, local overrides, encoded paths and paths outside the root. It skips HTTP and HTTPS targets, fragments and query contents. It never opens a network connection.

Review reference links, code examples, nested parentheses and heading anchors manually. The file list reflects the checkout. It cannot distinguish untracked files from committed files.

The privacy check recognizes absolute path tokens, home shortcuts, file URLs, account handles and common local host names. It examines code samples too. Review personal names, bare machine names, unusual punctuation and encoded text manually.

## Acronym register

The checker rejects mixed forms of URL, HTML, HTTP, JSON, SDK, API, CLI, UUID and ID at word boundaries. Extend the register and tests together.

## Tests

Tools/Policy/tests/Policy.rs passes in-memory file sets through the same audit and exit mapping as the binary. The suite checks every ring pair, path and alias failures, source spelling, literal boundaries and deterministic generated inputs. An in-memory directory reader tests traversal, exclusions, link rejection and read failures through to the exit status. Tools/Policy/tests/Documentation.rs checks both indexes, the acronym list, private tokens, read order and generated paths. The production file reader runs only in the separate repository check. The scan joins all scoped workers before returning.

## Swift package output

The scan skips real .build and .swiftpm directories directly under Examples/RuleLab, Examples/Airbnb, Examples/Infinum, Examples/Kodeco, Examples/Linter and Examples/Formatter. Symbolic links at these paths are rejected. Nested folders with the same names stay in scope.

## User guide

Policy checks the [installation guide](../Installation.md) and [DocC articles](../SwiftSift.docc/SwiftSift.md) with the other documentation.
Only the root article accepts the two exact DocC metadata lines used to define the technology root.
The documentation compiler validates the topic references. The archive belongs under target.

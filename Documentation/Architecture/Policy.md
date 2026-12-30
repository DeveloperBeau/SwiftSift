# Policy

The Policy binary checks Rust dependency directions and declaration spelling without external crates. Run the five commands in standards.md. Its only dependency is [RustSyntax](RustSyntax.md). Both packages are development tools.

1. The entry point collects paths to Rust sources and Cargo manifests below the repository root. It excludes Git metadata and its build output. It rejects symbolic links.
2. Policy matches files to the package register and passes each manifest to Architecture. The register distinguishes domain interfaces from domain logic. Each adapter lists the interfaces it implements.
3. Architecture accepts the registered package and explicit direct path dependencies. A dependency line uses the form `Values = { path = "../Values" }` for sibling packages at the root. Unknown tables, alternate paths and dependency aliases fail closed.
4. For fewer than 32 sources the checker runs serially. Larger packages use up to eight scoped workers. Each worker reads one file at a time and retains only dependency references. The checker processes worker results in path order.
5. RustSyntax emits declaration and path events. Naming validates declaration spelling. Architecture checks import roots, re-exports and qualified references to registered crates. The binary prints the first failure and exits with status 1. Success returns 0.

The checker covers direct declarations and simple bindings. It does not expand macros, infer roles, resolve Rust names or validate every destructuring pattern. Review those cases separately. Trait implementations defer method and associated constant names to their trait declarations. Review module spelling, generic type parameter names and complex closure patterns manually. The checker records module names for import resolution. It checks simple local bindings with or without a type or initializer and the first simple parameter of a closure. Review subsequent closure parameters manually. Also review closures with attributes, static closures and closures with explicit lifetime binders. The checker enforces names for const generic parameters. Inspect path attributes separately because the checker does not resolve source files included from another package. Uppercase constructor patterns require manual review. The interface prefix heuristic exempts IDs and the IPv4 and IPv6 prefixes. Other ambiguous acronyms may be flagged. Review those findings manually. Use one explicit root per import. Keep test code free of undeclared dependencies. Cargo and Clippy still check compilation.

## Acronym register

The checker rejects mixed forms of URL, HTML, HTTP, JSON, SDK, API, CLI, UUID and ID at word boundaries. Extend the register and tests together.

## Tests

Tools/Policy/tests/Policy.rs passes in-memory file sets through the same audit and exit mapping as the binary. The suite checks every ring pair, path and alias failures, source spelling, literal boundaries and deterministic generated inputs. An in-memory directory reader tests traversal, exclusions, link rejection and read failures through to the exit status. The production file reader runs only in the separate repository check. The scan joins all scoped workers before returning.

# Policy

## Build output

- Trap. Ignoring every folder named target hides unregistered source files.
- Evidence. A directory double exposed a hidden source in an unregistered target folder.
- Rule. Skip build output only at the root and in registered module folders. Check the workspace against those same registrations.

## Composition dependencies

- Trap. Treating the outer ring as unrestricted permits dependencies within it.
- Evidence. The matrix test failed on row 6, column 6 with an allowed composition pair.
- Rule. Test every ordered pair, including distinct modules on the same ring.

## Pattern matching

- Trap. A token after let can be a constructor.
- Evidence. The checker reported Some in its own pattern as a lower camel case violation.
- Rule. Distinguish constructors from simple bindings. Keep both in the test set.

## Nested comments

- Trap. A forbidden import before an inner comment can stay hidden even with broken nesting.
- Evidence. The original fixture left only valid code after the first closing delimiter.
- Rule. Place the forbidden import between the inner and outer closing delimiters.

## Raw C strings

- Trap. A quoted character in a raw C string can hide the code between two literals.
- Evidence. The regression test returned success for an undeclared Disk path between two raw C strings.
- Rule. Recognize the raw C prefix before scanning for ordinary quotes.

## Package names in paths

- Trap. A crate can refer to itself without declaring a local module of the same name.
- Evidence. The checker rejected Job::new() in Job as an undeclared dependency.
- Rule. Accept the package name in source paths while rejecting manifest dependencies on itself.

## Missing documentation entries

- Trap. Every link on a page can resolve while a required entry is absent.
- Evidence. An index with only the checker link passed link resolution and omitted the visitor. The index test detected the omission in both folders.
- Rule. Compare the resolved targets of each index with the module register.

## Acronyms outside the register

- Trap. A word elsewhere on the page can hide a missing register entry.
- Evidence. Moving ID to a later section left the page vocabulary unchanged. The register test rejected that page.
- Rule. Compare only the register section with the spellings from Naming.

## Binary target scope

- Trap. Reading an explicit binary declaration as part of the preceding table can grant it unrelated fields.
- Evidence. The manifest tests add a dependency directly after the binary path. It fails there and succeeds under a fresh dependencies heading.
- Rule. Require the two registered fields and keep the binary table separate until the next heading.

## Package build directories

- Trap. A broad exclusion for Swift package output also hides unregistered code.
- Evidence. The directory double found an unregistered Rust source under Sources in a nested .build folder.
- Rule. Exclude only real output directories at registered package roots.

## Documentation directives

- Trap. A DocC directive starts with the same character as an account handle.
- Evidence. The technology root and metadata declarations in the landing page both match the private token check.
- Rule. Accept only the two exact directive lines on that page. Scan all other text.

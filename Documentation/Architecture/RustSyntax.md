# RustSyntax

RustSyntax is a local development library with no dependencies. It extracts the Rust declarations and references needed for repository checks. It does not parse Swift.

1. The caller supplies one source string and a visitor.
2. The lexer borrows token slices, skips nested comments and replaces literals with opaque tokens. Unterminated comments and strings fail the visit.
3. Declaration headers, enum arguments and inherited trait scopes track nesting. The visitor receives declaration roles, module names, imports, qualified path segments and external crate declarations.
4. An error from the visitor ends the scan. All token storage belongs to one visit. The caller owns any retained names.

For files containing bars, the visitor pairs delimiters before emitting events. Unmatched or mismatched groups fail the visit. The visitor skips complete groups when finding the closing parameter bar. It marks parameter and loop patterns before checking closures. It leaves type annotations open to closures in constant expressions. The visitor distinguishes path separators from type annotations. It skips generic commas in explicit arguments, qualified paths and cast targets, including reference and function types.

The same type scan handles casts, callable traits and closure return types. It marks only complete angle groups within the type. Operators after the type belong to the expression. It leaves anonymous function pointer types outside parameter pattern checks. It scans from the preceding arm arrow to separate a block body from the next guard.

A loop pattern must end at an outer in token. A qualified path after for can start a pattern. A lifetime binder cannot. The arm scan counts nested control flow headers and skips generic arguments and closure parameters. The visitor marks binding patterns before checking each nested parameter list for commas. It then uses those commas to locate match arms and macro arguments.

To classify a bar after a block, the visitor locates the enclosing statement and scans forward. It skips inner and outer attributes and visibility. It reads item qualifiers before classifying local declarations, external blocks and braced macros. It checks each macro path segment and looks for a declaration name after a contextual keyword. An async block in value position does not end a statement. It leaves block operands in value expressions alone. A range can end before a loop body or take a block expression as its endpoint. The lexer keeps `..` and `..=` distinct. A space or comment before `=` leaves the initializer separator outside the range pattern.

Pattern scans leave constant arguments and complete array lengths open to expression checks. The delimiter table links array and macro separators to their opening delimiters. The visitor treats the outer braces of a macro invocation as argument delimiters. Nested blocks still admit statements. The statement scan uses that link to distinguish an array length from a new statement. An arm arrow ends the search for a closing bar. Commas inside a parameter list do not separate arms or macro arguments. It distinguishes operand blocks in conditions from the body of the arm. It recognizes the pattern argument of matches! without expanding the macro. Local checks distinguish a fallback from an initializer. A closing parameter bar can introduce a nested closure.

Closure checks recognize the first simple parameter, including ref and mut modifiers. The visitor does not resolve whether an uppercase name in a refutable pattern is a constructor.

The library checks a subset of syntax. It does not expand macros, resolve symbols or validate the full Rust grammar. Cargo and Clippy check compilation. See the policy page for manual checks.

The library unit tests check cast boundaries, qualified paths and control flow operands and statement boundaries. Tools/RustSyntax/tests/Visit.rs checks order, absolute paths, labels, cancellation and generated comment nesting. Tools/Policy/tests/Policy.rs checks the resulting names, diagnostics and dependency edges. The file reader is outside the library.

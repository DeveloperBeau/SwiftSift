# Rules

Rules checks statements from one complete parse. The only dependency is [Entities](Entities.md). The caller supplies the exact source buffer that produced the statements. The module returns ordered findings and proposed edits. It never writes changes.

1. Read each statement once. Reject out-of-order, overlapping or invalid ranges. Never return partial results on an error.
2. Check each binding separator against the current source. Clear the import set on a binding or conditional boundary.
3. Record exact module names in a set for the current block. Report each occurrence after the first. Comments and blank lines alone leave the block open.

## Rule register

| Rule ID | Trigger | Finding range | Proposed change |
| --- | --- | --- | --- |
| `assignmentSpacing` | A simple binding with a separator other than one ASCII space on each side of the assignment sign | The entire separator | Replace it with ` = ` |
| `duplicateImports` | A repeated plain import in one unconditional block | The repeated module name | None |

Names are compared by their original UTF-8 bytes. Matching is case-sensitive. The caller must retain the original source because offsets alone cannot prove ownership. Unsupported constructs stay outside the statement stream.

The import set borrows names and holds at most the number of distinct names in a block. No state survives an analysis. Behavior tests check exact ranges, stale separators and false positives. Flow tests cover order across rules, byte preservation, mixed gaps and generated blocks.

## File boundaries

The boundary analysis accepts one BoundaryRule and a complete lexical scan.
It runs separately from declaration checks. The [command](CLI.md) accepts one explicit selection per check or fix.

| Selection | Rule ID | Trigger and diagnostic point | Proposed change |
| --- | --- | --- | --- |
| `lint/leadingWhitespace` | `leading_whitespace` | A nonempty prefix of spaces, tabs, CR or LF after the optional byte order mark. Report its start. A single LF alone is clean. | Remove the complete prefix. |
| `lint/trailingNewline` | `trailing_newline` | Missing or repeated final breaks in nonempty content. Report the end or the start of the last break. | Append LF or retain the first complete break. |
| `format/linebreakAtEndOfFile` | `linebreakAtEndOfFile` | The last character other than space, tab or nonbreaking space is present and is not a line ending. Report the end. | Append the most common ending. Prefer LF, then CR, then CRLF on equal counts. |
| `format/linebreaks` | `linebreaks` | Each CR or CRLF at its first byte. | Replace the entire ending with LF. |

A CRLF pair is one break. Each diagnostic is a zero-width point in the original UTF-8 bytes.
Keep the byte order mark and exclude it from the content length. Empty content has no issues.
The linter may count each byte of CRLF as a separate break. Matching that correction can delete source text.
The library keeps the value and records a single ending.

The scan must pass Token.validate. A second leading byte order mark, null, vertical tab or form feed fails the check.
The leading rule also rejects an unexpected whitespace scalar or a byte order mark after leading spaces.
The selected family rejects comments containing its `swiftlint:` or `swiftformat:` marker until directive semantics are available.
The guard accepts a marker in a string segment, a backtick name or a hash-delimited pattern.
A comment in a string interpolation receives the same check as any other comment.
A slash in an operator before the last marker can open a bare regex.
If the byte after that slash is not plain whitespace, the analysis rejects the ambiguous source.
This also rejects compact division before a quoted marker.
More than 65536 changes in one source return an error without partial results.

The tests check exact messages, identifiers, positions, replacements, ending frequencies and the report limit.
Generated prefixes mix all four supported whitespace bytes. A separate flow test joins the scanner, rule and verifier.

## Keyword checks

The diagnostic analysis accepts one DiagnosticRule and the complete lexical scan.
It uses the same source, control character and directive checks as boundary analysis.
The limit is 65,536 findings per file and selected rule.

| Selection | Rule ID | Trigger | Severity |
| --- | --- | --- | --- |
| `lint/forceCast` | `force_cast` | A value followed by `as!` | Error |
| `lint/forceTry` | `force_try` | A forced attempt with `try!` | Error |
| `lint/fallthrough` | `fallthrough` | A transfer to the next case | Warning |

Each finding spans the original keyword and excludes the exclamation mark.
The analysis returns the findings in order. It never proposes an edit.
It ignores comments, quoted identifiers, literal text and member names.
A real expression inside a string interpolation is code.
A hash-delimited pattern supplies an operand even when the pattern is empty.
A gap or comment before an exclamation mark prevents a match.

The scanner tracks local expression context and up to 1024 nested scopes.
It distinguishes call labels, attributed parameter names and enum cases from statements.
Type headers open member lists. A keyword in a parameter label cannot start a type header.
A scoped import has no body. A variable named `actor` can precede a branch or a closure call.
An operand on the next line of an unfinished expression cannot start an actor declaration.
A reserved word after `actor` cannot name a type unless it is quoted.
`await` can continue an expression on the next line. `unsafe` needs its operand on the same line.
A member named `func` does not introduce a parameter list.
A key path can use a period before a subscript label.
A subscript can follow nested type arguments on the same line.
The scanner counts possible opening angles and grouped closing angles without storing type names.
A period can name a member on the same line. A line break before the keyword starts a new context.
The check separates conditional compilation expressions from the first line of the guarded branch.
Up to 1024 conditional compilation blocks can nest independently of the scope limit.
A first branch that starts with member access keeps the base value for a cast after `#endif`.
An empty first branch does not extend the value.
This check does not resolve types or validate a complete Swift grammar.
A compact bare regex after a keyword can expose its text as code.
Incomplete or ambiguous syntax can give a different result from the compiler.

Keyword tests cover malformed streams, original spans, clean alternatives, generated gaps and all three limits.
Command tests exercise real source scans, fix attempts and both reporters.

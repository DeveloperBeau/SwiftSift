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
A space, a nonbreaking space or a comment separates an exclamation mark from the keyword.
Swift can skip an unknown non-ASCII scalar and still attach a bang or slash to the preceding token.
Only the last scalar in the gap determines whether the operator is attached.
A combining mark can start a recovered name in the rule scan. It stays with any following identifier characters.
The keyword check retains words and unknown tokens with more than one scalar.
The reporter uses UTF-8 byte columns for Xcode and UTF-16 positions for lint JSON.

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
A negative integer can touch the opening angle before a subscript. A joined tilde in an expression is an operator.
A period can name a member on the same line. A line break before the keyword starts a new context.
The check separates conditional compilation expressions from the first line of the guarded branch.
Up to 1024 conditional compilation blocks can nest independently of the scope limit.
A first branch that starts with member access keeps the base value for a cast after `#endif`.
An empty first branch does not extend the value.
This check does not resolve types or validate a complete Swift grammar.

### Attached slashes

Swift can accept a bare regex where a syntax check sees an operator and unexpected code.
Keyword checks follow the syntax role.
For example, they skip a forced attempt inside `return/try! value/`.
An operand after `try/` can still contain a real attempt.
A member called `return` can divide its value.
A separated pattern remains a single operand.

The check records the scope depth and the next possible statement, condition body or case separator.
Nested tokens cannot resume the outer statement. A transfer at the same level can.
A switch that loses its subject to a statement can skip the rest of the enclosing block.
A mismatched bracket cannot close the containing function.
The scope and conditional limits still apply while skipping tokens.

A cast type can include a qualified name, optional suffix, group or generic arguments.
A suppressed constraint or negative integer can touch an opening angle in a type or attribute.
For example, `Box<~Copyable>` and `Vector<-1, Int>` both end at the closing angle.
A modifier such as `any` or `some` needs a following type. A qualified name can end in the same word.
An ampersand can join protocols. A prefix ampersand starts an operand.
A function type can carry attributes, typed errors, asynchronous effects and a result type.
Generic arguments return to the enclosing attribute or type name.
A closing angle can share an operator with an ampersand inside another argument.
The argument in `nonisolated(nonsending)` precedes the parameter list.
A member named `throws` or `rethrows` cannot introduce an error type.
A suffix attached to a custom attribute without a type can start unexpected code.
The final angle of the attribute and the suffix can share a token.
Swift can parse a suffix on a built-in attribute such as `Sendable` as part of the type.
The next parameter list then belongs to the type. A separated operator can start a new operand.
The check skips apparent casts and attempts directly inside a tuple or collection type.
A nested attribute argument can still contain a real cast or attempt.
An attached slash with a gap after it or a following period can end the expression in unexpected code.
Division with matching spaces or with both operands attached stays visible.
A later condition body, statement or interpolation boundary can resume checking.

A condition can include a `case` pattern. A switch case can include a `where` clause.
An `if` or `switch` expression can have its own header at the depth of an enclosing condition.
A closing scope drops the headers that started inside it.
The check stops at the 1025th pending header, even before the first opening brace.
A closure inside a condition can precede a call, a member access or an operator.
The token after the matching brace determines whether the condition continues.
The same check applies to a switch subject and to a case with a `where` clause.
An initial `case` or `#if` identifies a switch body.
Swift can treat a block beginning with `default` or an attributed default label as a trailing closure.
An operator on the same line can extend that subject. A later brace can supply the body.
A scalar literal, a regex, a key path or the type after a cast or type check cannot take a trailing closure.
A member such as `x.true` or `x.0` can take one. So can a collection, a subscript or a tuple.
Swift can read a run of question marks or exclamation marks as key path components even after a space.
For example, Swift can consume both marks of `??` after a bare key path and treat the next name as unexpected text.
Grouping the path in parentheses permits the right operand to take a trailing closure.
Each switch tracks its own key path. Commas and protocol compositions can occur inside generic arguments.
Swift accepts `<~` at the start of the root type arguments. It can parse the same token as an operator after a member.
A minus sign starts a negative integer at the start of an argument. An exponent or a fractional part marks a floating point value.
A binary subtraction, call or subscript between comparisons ends the path.
A tuple or collection type can contain a nested generic type. An integer can appear in that type's argument list.
An attribute can have expression arguments before the type. The check stops at the 1025th nested attribute in a key path.
A comparison inside a tuple or collection cannot close an outer argument list.
An implicit member, a macro or a range can supply an expression between comparisons.
A variadic parameter ends in `...` before a comma or a closing parenthesis.
An inline array can start with an integer count and `of` before its element type.
After the final angle a literal, a prefix operator or a new line before a group can start the right operand.
A space before a tilde can separate a type constraint from a modifier.

The subject can also be a type expression. The check distinguishes `any P` from the call `any(x)`.
An unqualified `inout` can introduce a grouped type. An ownership modifier can precede a collection type.
The specifier `nonisolated(nonsending)` needs a following type. A member with that name can be a call.
A comma in a tuple cannot supply the missing type.
After a direct type name, Swift can resume at the body even if the type arguments are incomplete.
After a group, a metatype or a completed specialization, a less-than sign starts a comparison.
A cast and a switch subject use the same check for that comparison.
A closure used as an operand can take a trailing closure before the switch body.
A postfix operator after a closure can precede another closure before the switch body.
A prefix operator can touch a bare regex. In `x/1/` the opening slash follows a value and starts no regex.
A comma or `where` can follow a trailing closure across a line break.
Neither token continues the subject. A colon on the same line needs a question in that subject.
When a switch still needs a body, recovery can cross an argument or interpolation boundary.
At file scope the check looks for a brace before the next statement or declaration that stops recovery.
The scan starts after a closing brace and stops at the next brace or earlier. Its ranges do not overlap.
A line break can instead return control to an enclosing ternary expression.
An immediately invoked closure after a completed body starts a new expression.
A new declaration starts after the previous body ends.
A detached group can end an incomplete condition.
An incomplete switch skips that group until its body or the enclosing end.
A case before the opening brace can prevent the switch from reaching its body.
A case separator on a new line can fall outside a recovered pattern.
A braced pattern or a second closer of the same kind can have the same effect.
The `while` after a `repeat` block ends the loop. It cannot start the next body.
An enum case declares a member. It cannot start a switch clause.
Argument labels and parameter names cannot start a header.
A comma on the next line can continue an argument list.

A pending type declaration owns its opening brace even if a label looks like a statement.
A catch clause follows a do body or another catch body.
A typed throw clause can separate the do keyword from its body.
An unexpected slash in a catch pattern or condition can hide an operand.
Checking resumes in the catch body. A line break can separate the pattern from `catch`.
A closure literal after `where` or another operator is part of the condition.
A second block after a trailing closure can be the body, even on the next line.
A bare catch or an else clause already owns its block.

On the same line, a call or subscript can continue a closure after a space.
After a line break, a comma or a where clause can continue the condition.
A leading period or prefix can start a new expression.
A detached infix after a completed statement can hide its operands.
An assigned or returned conditional can instead take that operator.
This also applies inside a call, subscript, interpolation or dictionary.
An argument label or ternary colon can introduce a value.
The word `in` starts the sequence in a loop. It ends the signature in a closure.
A following conditional can supply the sequence or start a statement in the closure.
A brace after a binding initializer on the same line can start an accessor block. A statement label or case separator cannot.
A standalone conditional can take one cast. Its type can include generic arguments or an attached suffix.

A slash in the same operator as a closing angle stays attached to that angle.
Optional type suffixes can appear between closing angles.
The first postfix slash in an argument can precede a closure.
The check balances parentheses and brackets up to the scope limit.
It stops at a brace, a statement separator, a mismatch or the end of the list.
It records that boundary so later slashes cannot use the same closure or rescan the same tokens.
A nested group can supply a missing close when its first matching closer is on the same line.
The group can consume a binding separator. A quote after that close can end the recovered expression.

Each depth holds at most one expression record for bindings and ternary operators.
A new statement drops the old binding. An infix on the next line can continue it.
An operator with space on its left and an attached operand can start a prefix expression.
A comment separates the operator from the next operand.
Assignment and a single question mark have their own roles.
A prefix such as `await` can take its operand on the next line.
A prefix such as `unsafe` needs an operand on the same line. A member with that name is a value.
A compilation branch ends any pending binding or question at its depth.
A closure on a new line starts without the binding or question from a skipped statement.
A header records how many ternary questions were open when it started.
When checking resumes at a condition body, it drops only the questions in that condition.
A colon on the next line can still finish the outer expression.
An enclosing declaration can still have more bindings.

A ternary colon belongs to its question at the same depth.
It can follow a closure literal and still leave the enclosing condition or case open.
A trailing closure before a line break can instead be the body of an `if` or `switch`.
A skipped operand can resume at the colon unless a line break or a repeated closer ends recovery of the ternary.

A comma after an unexpected slash can end a statement or continue a binding or condition.
A new line can start a real attempt before the next comma.
That comma resumes the skip at the same depth up to the recorded closure boundary.
A string interpolation has its own boundary. A call inside it has a separate argument list.
The check skips a recovered argument prefix and any complete tuple patterns before the closure.
A name after a comma can start a binding. An assignment starts its value.
A tilde before a name can introduce a suppressed type. A tilde before a number starts a value.

This pass keeps bounded local state. It does not repair the source.
Complex operators, malformed delimiters and ambiguous expressions can still give different reports.
This includes a broken function type, a misplaced cast or a switch body that resembles a closure.
An unclosed block, a misplaced separator or a second malformed expression can change where checking resumes.
An invoked closure followed by more arguments can expose an extra report after a malformed cast.
A misplaced infix or two adjacent operands in a broken argument list can also expose a report.
A line break before a group, a second closure or a nested interpolation in a broken call can change which attempt is reported.
A misplaced catch or a labelled statement can change how much code the parser skips.
A second expression after an incomplete condition can leave a cast visible or hide a body.
A quote in a compact pattern can stop the lexical scan.

Keyword tests cover malformed streams, original spans, clean alternatives, generated gaps and the limits on scopes, headers, directives and findings.
Command tests exercise real source scans, fix attempts and both reporters.

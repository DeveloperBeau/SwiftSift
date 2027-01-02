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
A postfix member chain retains the enclosing condition, case label, initializer and ternary question.
A nested directive can introduce the first member. The first ordinary statement resets the declaration role.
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
Attached question and exclamation marks after a key path are components of that path.
A separated mark is an operator. Its right operand can take a trailing closure.
In a switch subject, the operand after a separated `??` can take the first block.

SwiftLint 0.65.1 cannot parse an operator after a bare key path, such as `??` before a second argument.
Swift compiles that source. SwiftLint reads the rest as unexpected text and misses the finding.
The rule documentation describes no such exception, so Sift reports the finding.

After an isolated function type a separated operator can introduce a closure or an implicit member.
An attached optional suffix stays with the type.
A closure used as an operand can itself take a trailing closure before the condition ends.
Each condition, loop, catch pattern and switch tracks its own subject.
An availability condition ends at its matching parenthesis. A later condition can still take a trailing closure.
A shorthand binding can end with a type annotation. Its body starts at the brace after the type.
An initializer or a later condition supplies its own expression. A comma inside a type argument list keeps the annotation open.
An argument can contain a conditional binding. Its two names do not form a parameter label.
The body ends the binding role in a list, a subscript or an interpolation.
A label before a conditional statement differs from the colon before a value in an argument, a dictionary or a ternary.
Only questions inside the current condition can be consumed by its colons or commas.
A line break between the opening brace and the first token identifies a body.
The break can occur inside a comment. A later break after a statement has a different role.
A conditional compilation block inside the braces also identifies a body, even inside a nested block.
The scanner compares the last directive offset with the opening brace when the block closes.
An initial accessor name can also identify the body. Simple attributes can precede the name.
The pending call reads this decision at the matching close. A following operator or argument cannot turn the subject into a call.
A closure used as an operand has its own scope. Its first token does not decide the role of the next block.
A completed body releases a closure statement on the next line, including its infix operands.
Commas and protocol compositions can occur inside generic arguments of a key path.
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
The specifier `nonisolated(nonsending)` needs a following type.
A condition comma, `in` or `where` ends a key path or an isolated type at the outer level.
A member such as `.where` stays in the key path. Type arguments, tuples and attribute arguments own their commas. A member with that name can be a call.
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
A statement branch ends the pending binding or question at its depth.
A postfix branch continues the expression that owns the binding or question.
A nested directive at the start of a postfix alternate inherits the same base.
An empty inner branch leaves that base intact.
A type annotation, type alias or function signature cannot supply a base for a member chain.
The scanner reads the role at the depth of the directive even if its condition ends in parentheses.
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

## Call checks

A call check reads the same validated source and tokens as a keyword check.
The command selects one rule. Each rule below defaults to a warning and produces no edit.

| Selection | Rule ID | Trigger |
| --- | --- | --- |
| `lint/legacyRandom` | `legacy_random` | A call to `arc4random`, `arc4random_uniform` or `drand48` |
| `lint/legacyUigraphicsFunction` | `legacy_uigraphics_function` | A call to `UIGraphicsBeginImageContext`, `UIGraphicsBeginImageContextWithOptions`, `UIGraphicsEndImageContext` or `UIGraphicsGetImageFromCurrentImageContext` |
| `lint/xctfailMessage` | `xctfail_message` | `XCTFail` with no arguments or only an empty string |
| `lint/fatalErrorMessage` | `fatal_error_message` | `fatalError` with no arguments or only an empty string |
| `lint/discouragedAssert` | `discouraged_assert` | A literal `false` as the first argument of `assert` without a label |
| `lint/nslocalizedstringKey` | `nslocalizedstring_key` | A dynamic first unlabeled argument or first `comment` value in `NSLocalizedString` |
| `lint/nslocalizedstringRequireBundle` | `nslocalizedstring_require_bundle` | No direct `bundle` argument to `NSLocalizedString` |

### Finding a call

Keywords visits significant tokens in source order. It shares the scope and recovery state with Calls.
Locations in CallRoles tracks the role of the next token at each depth.
Keyword and call checks use the same statement boundaries.
They distinguish declarations, types, attributes and availability conditions from ordinary values.
The checks match a free function by name. They cannot distinguish a shadowing declaration from the library function at a call site.
A module selector such as `Swift::` and the selected name form one reference.
The two colons must be adjacent. The module name can end on an earlier line.
Trivia after the colons must stay on the same line as the selected name.
After a missing name, a new statement can start on the next line. An argument list still owns its contents.
The scanner keeps the entire range and compares the final name. A member access through a period remains a member.

Line breaks preserve the current expression before a member access, an infix operator, a trailing closure or a ternary colon.
A label between two trailing closures continues the call.
An invocation, subscript, operator or member can follow the last closure.
A declaration body ends the declaration. The next statement can start with a closure or an implicit member.
A switch label can continue through several binding patterns and a condition.
The first statement after the label can call a function.
ArgumentClause looks ahead from a possible opening angle. It records the last token examined and the ranges of matched pairs.
Closing an outer pair replaces its nested ranges. An unmatched comparison cannot join two separate ranges.
A line break or comma within a closed type argument list keeps the initializer, parameter default or switch header open.
A comparison can contain a closed list on its right.
A new name on the next line stops an unfinished comparison from taking the next declaration's closing angle.
A type modifier, attribute or effect can keep the type open across a line break.
Lookahead stops after 1024 nested angles or groups. Nested openers reuse the earlier scan.
A member macro can contain calls in its arguments.
An argument label can use a declaration keyword without starting a declaration.
A parameter can have one or two names before its colon. A keyword in either position belongs to the label.
The default value can contain an independent condition or a call with a trailing closure.
The signature determines whether the next group declares parameters.
This includes generic functions, operators, failable initializers, subscripts and macros.
A tuple in a case or catch pattern can contain calls, casts and throwing expressions.

ClosureParameters looks for the end of a signature after an opening group in a block.
The group can follow attributes or a capture list. Effects and a return type can precede `in`.
An async invocation after a tuple does not by itself make the tuple a parameter list.
A later loop or member named `in` cannot turn an ordinary statement into a signature.
Swift can recover a malformed signature at a later `in` when the expression starts with a closure.
A return type attribute can contain a closure with its own parameters, statements and terminators.
The scan remembers nested signatures in attribute arguments and the last token examined.
The lookahead stops at 1024 pending groups. The main scan enforces the same nesting limit.

Function signatures keep their result types through effects, attributes and protocol compositions.
A same-type requirement in a declaration header names a type. This also applies to initializers and functions without an explicit result.
An effect continues a function type. An `async` call on the next line can start a statement after a type.
An integer generic parameter such as `let N: Int` belongs to its declaration.
A pack expansion or ownership modifier can precede a type on the next line.
The opening parenthesis of `nonisolated(nonsending)` must be on the same line as the modifier.
Without it, `nonisolated` names a type and a line break ends that type.
TypePrefix records whether an attribute or an isolation argument precedes a name.
After a type attribute, an ownership word such as `sending` can name the type.
A name after `each` or `~` can also end the type.
A cast to a pack element ends before a binary ampersand.
An arrow inside the element's generic arguments or parameter group keeps the outer element open.
Attribute tracks qualified names and type arguments on a declaration or type.
On a declaration, `_implements`, `_dynamicReplacement`, `_specialize`, `derivative` and `transpose` can name a target such as `f()`.
That name is a reference. Arguments of a nested attribute can contain calls.
A qualified attribute or a type attribute with the same name takes ordinary expressions.
A declaration can follow a closure signature, a switch label, a transfer or a compilation condition.
Commas in a type or requirement list preserve the role of its next attribute.
The argument list of an attribute can contain a cast. The scanner saves the enclosing cast at the opening parenthesis.
The matching close restores the type, pack element and statement state. A malformed closer releases abandoned groups.
An actor or macro declaration can follow attributes, modifiers, a switch label, a closure signature or a return.
A type annotation or a ternary colon can instead introduce a name such as `actor`.
A member case declares a name. A pattern in a conditional initializer can contain a call.
A condition in a default argument or property initializer owns its commas.
The following expression can contain calls and forced attempts at the declaration depth.
A comma in a condition cannot start another localization argument.
The next argument starts after the entire conditional value.
An attributed function type after `case is` leaves the following expression visible.
Without `is`, Swift rejects that pattern when checking types.
On that invalid input SwiftLint can skip calls that the Swift parser and Sift still identify.

The first unescaped `willSet`, `didSet` or `init` after simple attributes suppresses the outer call diagnostic.
This includes a body that begins with `didSet()`. A qualified or generic attribute ends the accessor check.
BlockPrefix reads the direct tokens of the block for both conditions and ordinary calls.
Nested argument groups have their own depth. An unfinished attribute cannot cause another scan of the remaining file.
Calls inside the body keep their own locations.
CastType recognizes the type after `as` or `is` and standalone types introduced by `any` or `inout`.
A cast can end before an operator. A call after that operator belongs to the expression.
A spaced closing angle can finish a type before a new statement.
A word like `sending` can name the type when the next token cannot start one.
A binary tilde leaves its right operand visible. A prefix tilde can start a suppressed constraint.
A qualified attribute belongs to the type until the scanner has consumed its name.
A separated exclamation mark can act as a binary operator after a value. A prefix can start a new line.

A key path root names a type. Its `.Type` or `.Protocol` suffix denotes a metatype.
The same word after a property or a subscript names a member. A subscript in that path can contain a call.

A parenthesis can follow the name on the same line. A trailing closure can supply the call without parentheses.
A list of labels alone makes a function reference. A subsequent invocation can call that reference.
A condition can end with a name immediately before the body. The surrounding syntax determines whether that brace opens a trailing closure.

### Classifying arguments

CallArguments reads values and labels only at the direct depth of its call.
A nested invocation has its own state. A label in that invocation cannot supply the outer bundle.
String delimiters, layout, content and interpolation have different roles.
An empty string literal can have raw delimiters. An interpolated string is dynamic.
The message checks count one blank content line as empty.
Adjacent multiline delimiter lines have no content line and pass those checks.
An empty raw content line with one final continuation still has two layout breaks and triggers both checks.
Interior continuations or extra spaces keep a message from being empty.
An expression of string literals joined by binary operators can remain static for the key check.
Assignment and a conditional expression require evaluation.

CallSpecializations saves the current argument list at a possible opening angle.
TypeArguments checks nested names, type attributes and groups. SwitchSubject uses the same type checks.
A closing angle and the following token can establish a specialization. The saved list then replaces the tentative arguments.
At the end of an unfinished call, a closing angle alone completes the type list.
Swift can read the end of a cast type and the next operator from one token.
The call check counts the closing angles before treating the suffix as part of the next expression.
A comparison leaves its commas in the argument list.
A literal, a completed group, an implicit member or a metatype cannot take another specialization.
An explicit member can take type arguments. So can a property in a key path without a root.
Bare `Any` cannot take type arguments. The escaped name and a member named `Any` can.
A prefix such as `repeat` can introduce an implicit member.
The gaps around an operator distinguish a prefix from a name in a comparison.
A member, cast type or key path root with the same spelling can end the preceding operand.
The words `any`, `some` and `each` can name types after a modifier or in a composition.
The words `any` and `some` can also name values in a comparison. An abandoned candidate releases its saved lists.
An expression inside an attribute can call another function while the enclosing type remains open.

### Findings and limits

The key check points to the first token of each dynamic value. Other call checks point to the start of the reference, including any module selector.
Nested invocations can finish first, so the check orders findings by their original byte offsets before returning them.
Syntax recovery can report an unfinished call at the end of a file. A failed scan or invalid stream returns no analysis.

The scope limit is 1024. The scanner also limits saved call argument lists to 1024 and findings to 65,536.
The rule tests exercise each limit, invalid streams, Unicode ranges, incomplete calls and reuse after failures.
Command tests interleave calls, references, nested attributes, comparisons, static values and controls.
They verify profile levels, Xcode and JSON output, failed reads and read-only fixes.

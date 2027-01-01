# Rules

## Repeated imports

- Trap. A file-wide set reports imports separated by unrelated declarations.
- Evidence. The same name can appear on both sides of a conditional region. A canonical binding also ends an import block even though it has no finding.
- Rule. Clear the set on either boundary and report later imports without removing them.

## Spacing edits

- Trap. A search for assignment signs also finds comment text, raw strings and custom operators.
- Evidence. The mixed Unicode input contains five assignment-like fragments. Only two separators need edits.
- Rule. Check parsed separators only. Replace the entire separator in a single edit and preserve every surrounding byte.

## Complete line endings

- Trap. Counting every CR and LF separately can delete the final value.
- Evidence. A reference correction on a binding with two CRLF endings removed the digit before the first CR. Correcting leading CRLF pairs also removed part of the first keyword.
- Rule. Read each CRLF as one ending. Remove only complete whitespace ranges and preserve the byte order mark.

## Diagnostic positions

- Trap. The position to display may differ from the first byte to delete.
- Evidence. Three final LF bytes put the warning at the third ending and the deletion at the second.
- Rule. Record the diagnostic point separately from the edit span.

## Markers after a slash

- Trap. A quote inside a bare regex can start an apparent string in the scanner.
- Evidence. Two regexes containing triple quotes hid a real disable comment between them. Swift parsed the source and the formatter left the disabled lines alone.
- Rule. Reject a possible bare regex before a matching marker. Keep accepting unambiguous quoted text.

## Keywords and source context

- Trap. A keyword can name a member or an argument label. String content can contain real code.
- Evidence. A member named `try` followed by an exclamation mark has no finding. An interpolated forced try has one.
- Rule. Inspect lexical roles and adjacent tokens. Keep the original offsets for reports.

## Keywords in signatures

- Trap. A parameter label can look like the start of a type header.
- Evidence. Swift accepted a function with the label `class` and a forced cast in its body. Treating the label as a declaration hid that cast.
- Rule. Identify a header outside parameter and argument lists. Keep its member scope separate from the bodies of its methods.

## Type headers and executable blocks

- Trap. A type keyword can appear in an import or in an expression.
- Evidence. A scoped import hid a transfer in the next switch. A guard on a variable named `actor` hid a forced try in the else block. A returned closure after `actor` also lost its first forced operation.
- Rule. Check the declaration position, name and header before treating the next brace as a member list. Exclude unquoted reserved words as actor names.

## Conditional member access

- Trap. A conditional compilation block can form part of an expression.
- Evidence. Swift accepted a forced cast after a conditional call to a member. Resetting the operand after every directive missed the cast.
- Rule. Preserve a value across a closing directive when the first branch starts a member access. Keep a standalone condition separate.

## Continued operands

- Trap. A new line can start a statement or continue an unfinished expression.
- Evidence. An actor value after a binary operator consumed the next closure as a type body. A member named `func` also hid a forced try in the right operand.
- Rule. Check whether the previous token can finish a statement. Preserve the role of a declaration keyword until its name has passed.

## Subscript labels

- Trap. A bracket following a period can open a key path subscript.
- Evidence. A label named `fallthrough` produced a warning after a key path period and after nested generic arguments.
- Rule. Recognize subscript labels after a value, a member period or a matched type argument list. A bare comparison operator cannot close a type argument list.

## Contextual prefixes

- Trap. A word that introduces an expression can also stand alone.
- Evidence. The compiler accepted `await` with its operand on the next line. It treated `unsafe` in that position as a name and parsed the next `actor` as a declaration.
- Rule. Check the line break and the prefix before carrying an expression into a possible declaration.

## Empty regex literals

- Trap. An empty regex has no pattern token.
- Evidence. SwiftLint reported a cast following an empty hash-delimited regex at the keyword after its closing hashes.
- Rule. Treat the closing delimiter as the end of an operand. Keep the contents out of keyword checks.

## Attached slashes and keyword checks

- Trap. Treating every pair of slashes as a pattern hides real expressions. Treating every word between them as code adds reports.
- Evidence. SwiftLint skipped the attempt in `return/try! value/` and reported it in `try/try! value/`. A closing parenthesis in `return/[)]/` exposed a later cast when it popped a bracket.
- Rule. Keep the statement role and its nesting depth. Only a matching closer can end a nested scope. Keep checking depth limits while skipping unexpected tokens.

## Slashes after casts

- Trap. A slash next to a type can start a division or leave the rest of the expression outside the syntax tree.
- Evidence. SwiftLint reported the inner attempt in `a as! T/(try! b())` and skipped it in `a as! T/ (try! b())`. It still reported an attempt in the next condition body.
- Rule. Track the end of the cast type, both sides of the operator and the next statement boundary.

## Header lifetime and generic closers

- Trap. A word such as `switch` can label an argument. A gap before a group of closing angles can look like a gap before the slash.
- Evidence. A label in one call changed the next call's findings. A split generic type left the next forced cast silent even when an attempt after the same slash was reported.
- Rule. Keep a header only for its own scope. Check the position of the slash within the operator. Test a skipped attempt as well as a skipped cast.

## Conditions and closures

- Trap. A brace can open a closure within a condition. A trailing `while` can end a loop.
- Evidence. A closure before a case pattern hid the check in the real body. A repeat condition hid the next switch case and exposed a skipped call in a later binding. An enum case also changed a later property check.
- Rule. Retain the condition through a closure call. End it at the real body. Keep repeat blocks and enum cases separate from new conditions.

## Arguments after a cast

- Trap. The next closer after a cast can belong to a nested call. A comma can also separate bindings.
- Evidence. In `let v = f(a as! T/ , g(try! b()), { try! z() })`, SwiftLint reported the attempt in the closure and skipped the one in the nested call. An interpolation around the cast behaved differently from a call.
- Rule. Balance delimiters and retain the enclosing expression role. Check both attempts and the first independent statement.

## Operators after a closure

- Trap. A closing brace can belong to a closure inside a switch subject or condition.
- Evidence. A comparison after a closure hid the attempt in the body. A call in a case condition also hid the attempt after the colon.
- Rule. Keep the enclosing header until the next token identifies the role of the brace. Check the operator spacing.

## Binding boundaries

- Trap. A line break can start another statement or continue an initializer.
- Evidence. A new call borrowed an earlier binding after a skipped cast. A leading infix lost its own binding. A negative literal behaved differently from subtraction between names.
- Rule. End the old binding when a statement resumes. Separate an operator attached to its right operand from an infix. Test the same call in both roles.

## Colons in a condition

- Trap. A colon can belong to a ternary inside a case. A closure can end just before it.
- Evidence. A ternary in a case condition hid the first attempt in the case. A closure literal before the colon hid the next condition body. SwiftLint reported both attempts.
- Rule. Match a question before consuming its colon. Keep the condition through both operands. Test a closure literal and a trailing closure on both sides of a line break.

## New lines in a recovered expression

- Trap. One skip across the rest of a call can hide a real attempt. Ending the skip at the first new line can expose an extra attempt.
- Evidence. SwiftLint reported the attempt on the next line after a comma. It skipped the attempt in the closure after the following comma on that line. A binding also leaked from one compilation branch to the next.
- Rule. Resume at the new statement. Check the next comma at the original depth. End pending bindings and questions at each branch boundary.

## Operands after a prefix

- Trap. A contextual prefix can look like a complete value. A member can have the same spelling.
- Evidence. The operand after `await` kept the binding across a line break. The operand after `unsafe` kept it only on the same line. A member named `await` ended the binding before a new prefix expression.
- Rule. Check the member period and the line break. Count both kinds of comment as space when checking operator attachment.

## Closing a nested call

- Trap. A nested call can supply a missing close to the enclosing call. An interpolation can leave a quote after that close.
- Evidence. A line break before the first matching closer exposed the inner attempt. Moving it after that closer hid the attempt. A quote after the recovered group also hid an attempt in a later closure.
- Rule. Check line breaks up to the first matching closer. Keep the group balance separate from the position where reporting resumes.

## Returning to a body

- Trap. A brace can begin a new statement or end a condition. The two roles have different effects on a binding.
- Evidence. An invoked closure after a skipped cast borrowed a binding from the previous line. A missing ternary operand before an if body exposed a later attempt. Removing all bindings hid an attempt in a second initializer.
- Rule. Clear the previous expression at a new statement. At a condition body, clear only the questions from the condition. Check a single closer and a nested call separately.

## Catch conditions

- Trap. Treating a catch pattern as a statement can hide the catch body.
- Evidence. SwiftLint reported an attempt in the body after both `catch let e where/x/` and `catch let e where e as! T/`. A member named `do` did not start a catch chain. A label followed by `do` took the brace of a pending actor declaration.
- Rule. Keep the role of a do or catch body until the next token. Give a pending type its brace first. Check a typed throw clause and a second catch.

## Operators on the next line

- Trap. A trailing block can become the body of a statement before the next operator.
- Evidence. SwiftLint reported an attempt in the body after a comparison on the same line. Moving the comparison to the next line hid that attempt. A returned conditional still allowed an infix on the next line.
- Rule. Track whether a conditional supplies a value. Separate an attached type suffix from an operator with spaces. Check calls, subscripts and switch subjects on both sides of a line break.

## Conditions inside expressions

- Trap. A second block can follow either a closure in a condition or a complete body.
- Evidence. An assigned `if` with a trailing closure lost the attempt after an `else if`. A standalone `if` gained an extra report. A line break before a catch pattern hid the body.
- Rule. Wait for the token after the closing brace. Keep the role of the condition until its body ends. Test a new closure after a complete body.

## Nested ternary expressions

- Trap. A question at the same depth can belong to an outer expression.
- Evidence. A colon on the line after a nested switch hid all later attempts in a function. A label on a call also hid an operand that a statement label correctly excluded.
- Rule. Record the questions that precede each header. Keep those questions when the body resumes. Test the false branch and later statements.

## Cast type boundaries

- Trap. One name can be only the start of a cast type.
- Evidence. A slash after `any P`, `A & B` or a function result exposed an extra attempt. An attribute can touch a parameter list or take arguments of its own.
- Rule. Track type composition, grouping and effects before classifying the slash. Compare the same cast with a spaced divisor and an attached slash.

## Closure signatures and sequences

- Trap. The word `in` can end a signature or start a sequence.
- Evidence. SwiftLint skipped a detached operand after a standalone conditional inside a closure. It reported the same operand in a loop sequence.
- Rule. Check the pending header at the current depth. Test the same conditional in both positions and inside a loop with a closure.

## Attribute and effect names

- Trap. A parenthesis after a name can belong to the next expression.
- Evidence. The statement after a cast to `Foo.throws` lost a real attempt. A slash after a function type with a generic attribute exposed an extra attempt.
- Rule. Keep the owner of generic arguments. Separate a qualified name from a function effect. Check the next statement and both sides of an operator.

## Switch subjects

- Trap. A closing brace does not always finish the switch.
- Evidence. Swift parsed a block starting with an attributed default label as a trailing closure before a same-line operator. An initial `case` or `#if` made the block the body.
- Rule. Test the following operator on each side of a line break. Keep the outer ternary question separate from the subject.

## Separators after a switch subject

- Trap. A trailing closure can look like the last block in a switch expression.
- Evidence. SwiftLint skipped an attempt after a comma inside a function. It reported the attempt at file scope. It also reported the attempt when the subject was a scalar literal.
- Rule. Check the subject and the enclosing scope. Pair each separator with an initial case label. Keep a control in the following function.

## Attribute suffixes

- Trap. A suffix on a generic attribute and a suffix on a built-in attribute can have different roles.
- Evidence. After the custom attribute SwiftLint skipped the first attempt in a division. After the built-in attribute it reported both attempts. A fused closing angle changed the first result in Sift.
- Rule. Retain the owner of a closing angle. Test both suffixes, both operator spacings and the statement that follows.

## Key path components

- Trap. Spaces around `??` can suggest that a key path has ended.
- Evidence. Swift parsed both marks after a bare key path as components. SwiftLint reported both attempts after the switch. It skipped both when the path was in parentheses.
- Rule. Test the same marks after a bare key path and a grouped key path. Check collection and tuple subjects separately from scalar literals.

## Generic key paths in switch subjects

- Trap. A separator inside a type argument can look like the end of a key path.
- Evidence. SwiftLint kept both attempts for key paths rooted in `Dictionary<String, Int>` and `Box<A<B>&C>`. The check lost both.
- Rule. Count the angles within the subject. Test the same operator inside the type and after the final angle.

## Prefix operators before patterns

- Trap. A bare pattern can follow an operator without a space.
- Evidence. SwiftLint reported both attempts after a switch on `!/p/`. It skipped both after `x/1/`.
- Rule. Check whether the slash follows a value. Test a prefix, a division and a member access after the pattern.

## Generic arguments after a cast

- Trap. An opening angle can share a token with a tilde or a minus.
- Evidence. A switch on a value cast to `Box<~Copyable>` lost both later attempts. A slash after `Vector<-1, Int>` exposed a skipped attempt.
- Rule. Check both openers at each generic depth. Pair the cast with a key path and a subscript label. Use both spacing forms of the slash.

## Expressions between comparisons

- Trap. A pair of angles after a key path can enclose an expression.
- Evidence. SwiftLint skipped two attempts after a switch with `a - b` between comparisons. It reported both for a type composition and a negative integer argument.
- Rule. Check the position of the sign. Test the same separator after a type, a grouped expression and a nested attribute. Keep a real switch body as a control.

## A postfix operator between closures

- Trap. Recovery can treat the first closure as the end of the subject.
- Evidence. SwiftLint reported the attempt in a switch case after two closures separated by a postfix slash. The check lost that attempt.
- Rule. Allow another opening brace after the operator. Test a line break before that brace.

## Comparisons inside a group

- Trap. A greater-than sign inside a group can look like the end of an outer type argument.
- Evidence. SwiftLint reported the attempt in a case after `(a > 1)` and a trailing closure. The check skipped the case. A range, an implicit member and a macro between comparisons had the same effect.
- Rule. Record the angle depth of each group. Test comparisons alongside variadic parameters and inline array types. Check both the real case and the next binding.

## Type specifiers and calls

- Trap. A contextual name followed by parentheses can be a specifier or a call.
- Evidence. SwiftLint reported two attempts after a switch on `nonisolated(nonsending) () async -> Void`. It skipped both when the following type was absent. A closure used as an operand could itself take a trailing closure.
- Rule. Check the name, the qualifier and the next type together. Interleave grouped expressions and types with the same spelling. Check the following case after a closure operand.

## Comparisons after an isolation specifier

- Trap. A less-than sign after a type can start a comparison or a list of type arguments.
- Evidence. SwiftLint reported the attempt in a switch case after `nonisolated(nonsending) (T) < y`. It skipped that attempt after `nonisolated(nonsending) T < y`. A comma immediately after the specifier left a tuple element without a type.
- Rule. Track the start and the end of the type. Test function results, grouped commas and direct names with the same following expression.

## Unicode gaps before operators

- Trap. Swift can skip a scalar between two tokens without separating an operator from its operand.
- Evidence. A nonbreaking space between `try` and a bang removed the diagnostic. An em space kept the diagnostic. After a name and a nonbreaking space, the cast started at byte column 4 and UTF-16 column 3.
- Rule. Preserve the original spans. Distinguish an unknown scalar from a name that starts with a combining mark. Check both reporters and the unchanged input.

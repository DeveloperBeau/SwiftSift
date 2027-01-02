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

- Trap. Question and exclamation marks can be key path components or an operator.
- Evidence. Swift reads attached marks as components. After a space it reads an operator, even before an implicit member with a closure. Treating that member as a component hid every finding in the condition and the body.
- Rule. End the path at a separated mark. Test a name, a closure and an implicit member as the next operand.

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

## A reference followed by a call

- Trap. Parentheses after a name can list argument labels without supplying values.
- Evidence. SwiftLint skipped a reference to `assert(_:)` and flagged its invocation with `false`.
- Rule. Keep the name until the next value list or trailing closure confirms an invocation. Test the reference alone too.

## Generic commas and nested calls

- Trap. A comma after an opening angle can belong to a specialization or a comparison.
- Evidence. In a localization call, `A<X, Y>.key` kept the next unlabeled argument in the key position. In `a < b, c > d`, the key started at `c`.
- Rule. Keep the direct arguments until the following syntax settles the role of the angle. Test a call inside an attribute and a call inside an ordinary tuple separately.

## Diagnostic order in nested calls

- Trap. A nested call finishes before its enclosing call.
- Evidence. The outer localization lookup started before the inner lookup. Reporting on close reversed the order of the two bundle diagnostics.
- Rule. Order the original spans before reporting. Check both the key and the comment when a nested call separates them.

## Call names in key paths

- Trap. The context keeps an empty spelling for the backslash before a key path root.
- Evidence. A recovered root named like a random function produced a warning. A call inside a key path subscript still needed its warning.
- Rule. Check the previous token boundary for a backslash. Leave later subscript arguments and string interpolation available to call checks.

## Operators after a generic argument

- Trap. The scanner can read the last angle and the next operator as one token.
- Evidence. In `x as A<B,C>+other`, the comma separates types. In `A<B,C>+other`, Swift reads two comparisons. A space between `&` and its operand can also change the role of an earlier comma.
- Rule. Count the angles before classifying the suffix. Test required types, possible specializations and prefix operators together.

## Line breaks inside calls and declarations

- Trap. A line break can end an initializer or continue it.
- Evidence. A member call on the next line lost its argument. A leading colon hid the last ternary operand. A second binding in a switch label hid the first call in the body.
- Rule. Check the next token before ending a statement. Keep switch patterns in the same label through the last binding.

## Calls after function types

- Trap. A result type before a brace looks like a call with a trailing closure.
- Evidence. A function with an async result named like a random function gained an extra warning. A call after a cast to a function type still needed a warning.
- Rule. Track the declaration through its effects and result. End a cast before the next operand.

## Empty multiline messages

- Trap. A multiline literal can have no content line or one empty line.
- Evidence. SwiftLint accepted adjacent delimiter lines and a line continuation. It reported a single blank content line.
- Rule. Count layout breaks separately from content. A single final raw continuation can close one empty content line. An interior continuation adds another break.

## Type arguments inside initializers

- Trap. A comma can belong to a generic clause, a parameter list or a group of bindings.
- Evidence. A constructor with two type arguments hid a nested call in a property initializer. A comparison before the next property also contained a left angle.
- Rule. Keep the initializer available through the closing angle. Let a new annotation start a type. Check both in members and parameters.

## Observers following a function name

- Trap. A brace after an unqualified name can start an observer.
- Evidence. SwiftLint skipped the initial name before an attributed `willSet` block. It also skipped the outer name in `drand48 { didSet() }` and reported it when the first word was escaped. It still reported calls inside the attribute arguments and the observer.
- Rule. Inspect the first word after the attribute list. Continue checking the body and every nested expression.

## Contextual names before comparisons

- Trap. A contextual modifier can also name the left side of a comparison.
- Evidence. In `any < b, c > d` the comma separates two arguments. In `any P<B,C>` it belongs to the type.
- Rule. Require a name after the modifier. Track whether the preceding token can take a specialization.

## Line breaks inside type arguments

- Trap. A closing angle at the start of a line can look like a prefix operator.
- Evidence. The call in a multiline property initializer disappeared after the last type argument. A comparison before another declaration needed the line break.
- Rule. Record the range through a closing angle. Keep the boundary after an unfinished comparison. Check nested lists, switch labels and switch subjects.

## Type names in declarations

- Trap. An actor name can follow attributes or a switch label. The same word can appear as a type or value.
- Evidence. A modifier before an actor exposed its last constraint as a call. An annotation ending in `actor` hid the call on the following line.
- Rule. Distinguish declaration positions from annotation and conditional expression positions. Check the header and the following body together.

## Members before angle brackets

- Trap. A leading period does not always introduce a member that can take type arguments.
- Evidence. SwiftLint selected `X` as the key after `.c<S,X>.k`. It selected the next argument after `a.c<S,X>.k`.
- Rule. Track the base of the member. Keep key path properties distinct from a metatype on the root.

## Calls after a type annotation

- Trap. A contextual word at the start of a line may introduce a function effect or an invocation.
- Evidence. A call inside `async(drand48())` went missing after an alias for a tuple. An async function type still needed its result type.
- Rule. Check what follows `async`. Keep the declaration open for its effect list and arrow.

## Calls after closing braces

- Trap. A closing brace can finish a declaration or one argument of a call.
- Evidence. A call in `Button { a() } label: { b() }.frame(width: drand48())` lost its warning. A new closure after a function body also lost calls.
- Rule. Preserve a label between trailing closures. End a declaration at its body. Test the first expression after both braces.

## Declaration targets in attributes

- Trap. A declaration attribute can refer to a function by writing its name with parentheses.
- Evidence. `@_implements(P, drand48())` gained a warning. A nested attribute argument and a type attribute with the same spelling still needed warnings.
- Rule. Determine the owner of the attribute before reading the target. Give nested argument lists their own context.

## Line breaks in declaration headers

- Trap. A generic parameter can start with `let`. A modifier or an effect can end a line.
- Evidence. An integer parameter hid the scope of an enum. A wrapped pack expansion exposed its type as a call. A comparison used a closing angle from the next actor declaration.
- Rule. Preserve the pending member scope and the type after a modifier. End lookahead before an unrelated name on the next line.

## Contextual prefixes and member names

- Trap. A word can require an operand or finish a reference.
- Evidence. SwiftLint selected different keys for `repeat .c<S,X>.k` and `a.repeat .c<S,X>.k`. The spaces in `consume <S,X>.k` and `consume < S,X>.k` also changed the selected key.
- Rule. Check the base, the preceding type and the gaps on both sides of the operator. Keep a line break in a comment visible.

## Pack elements and type names

- Trap. An ampersand after a cast can be a binary operator. A modifier can be the last name in the type.
- Evidence. The cast in `a as each T<() -> V> & drand48()` hid the call. A declaration ending in `each any` hid the first call on the next line.
- Rule. Keep the outer pack element through nested function types. End it before a binary ampersand. Check which modifiers can still precede a name after an attribute or an isolation argument.

## Labels before default values

- Trap. A keyword before a parameter name can look like a condition or a declaration.
- Evidence. The label in `func f<T>(for a: V = drand48 { 1 }) {}` hid the call. Treating the entire parameter list as labels exposed the body of a real condition.
- Rule. Classify the names before the colon. Parse the default as its own expression.

## Module selectors and call sites

- Trap. A pair of colons can look like a label followed by a type annotation.
- Evidence. A call to `Swift::fatalError()` lost its warning. A selector inside a type argument also split a localization key.
- Rule. Read a module selector with its name before classifying labels or types. Retain both the full range and the selected name.

## Accessor prefixes

- Trap. Searching for an attribute's closing parenthesis can revisit the rest of a malformed file for every call.
- Evidence. Doubling a repeated unclosed prefix nearly quadrupled the scan time. A qualified attribute also suppressed an ordinary closure.
- Rule. Read the prefix once at the depth of its block. Recognize simple attributes before an accessor, including `init`.

## Casts in attribute arguments

- Trap. A cast in an attribute argument can overwrite the enclosing type or lose its own generic arguments.
- Evidence. A comma inside `Box<A, B>` moved a localization warning from the key to `B`. The outer cast still needed its type after the attribute.
- Rule. Save the surrounding cast at each attribute argument list. Restore it only at its matching close.

## Attribute ownership across boundaries

- Trap. A closure signature can precede a declaration. A comma can precede a type inside a requirement.
- Evidence. A replacement target after `in` gained a warning. A call inside the second type argument lost one.
- Rule. Keep declaration attributes together across a transfer or a case label. Keep type attributes inside generic and requirement lists.

## Prefix operators after a type

- Trap. A contextual modifier can be a complete type. A separated exclamation mark can be an operator.
- Evidence. A type named `sending` hid a call on the next line. The right operand of `a ! drand48()` also lost its warning.
- Rule. Check whether a type can follow the modifier. Use the operand and gaps on both sides to distinguish an operator from a type suffix.

## Parameter declarations and patterns

- Trap. A group after a closing angle can declare parameters. A group after `let` can contain expressions.
- Evidence. A generic function reported an attribute target as a call. A case tuple hid a real call and a forced attempt.
- Rule. Classify the signature and the pattern before opening the group. Exercise both with a call in the body.

## Commas after a comparison

- Trap. A later attribute can have type arguments even when a comparison in the preceding default value has no closing angle.
- Evidence. After `x < y,` the closing angle of a generic attribute incorrectly kept the previous parameter open.
- Rule. Keep the ranges of matched pairs. Check the commas before, between and inside nested clauses.

## Closure parameters and attributes

- Trap. A capture list or an attribute argument can precede the parameter list. An attribute argument can contain another closure.
- Evidence. The target after a capture list gained a warning. A tuple followed by an async call lost a warning.
- Rule. Confirm the signature at `in`. Track matching groups by depth and keep nested arguments visible.

## Statements after a condition

- Trap. Two adjacent blocks can also be a condition body followed by a closure statement.
- Evidence. The expression after `if true { b }` lost calls, casts and attempts. A call condition could still take the first block as a trailing closure.
- Rule. Use the final subject to decide whether it can take a closure. Check the first operand after both blocks.

## Line breaks around module selectors

- Trap. A line break before the colons and one after them have different meanings.
- Evidence. A missing selection after `M::` moved a later warning to the module and exposed a call inside a broken argument.
- Rule. Keep a selected name on the line of the colons. Resume a separate statement at its own location.

## The first token inside a brace

- Trap. A call can take a trailing closure even when its last statement ends on another line.
- Evidence. A break immediately after the opening brace exposed the next call. A break after the first statement left it hidden. A nested conditional compilation block also exposed the call.
- Rule. Check the gap before the first token. Keep compilation directives inside the block separate from earlier directives and from text inside comments or strings.

## Effects and loops

- Trap. An async call can follow a parenthesized expression. A later loop also contains the word `in`.
- Evidence. The first expression in a function body lost a forced attempt. A closure in a return type attribute made a parameter target look like a call.
- Rule. Check the token after the effect. Keep statements inside an attribute argument separate from the outer signature.

## Shorthand bindings

- Trap. A condition can end with a type annotation and no initializer.
- Evidence. The closure after a typed binding lost its first operand. A comma inside a generic type did not start a new condition.
- Rule. Close the condition at the end of the type. Release the type at a separate condition or an initializer.

## Condition names before a body

- Trap. A brace after a name can start a trailing closure. Another brace can open the next statement.
- Evidence. A multiline body made a bare name look like a call. A body starting with `didSet()` hid a forced attempt after the next closure.
- Rule. Use the same body decision for the pending name and the following expression. Ignore attribute arguments and unrelated operand closures.

## Conditional expressions in lists

- Trap. The colon in an argument can introduce an expression with a typed binding.
- Evidence. A call after a labelled conditional disappeared. A type in an argument gained a warning. A comma in the first arm of a ternary hid the last call in the other arm.
- Rule. Keep value colons separate from statement labels. End the binding at its body. Preserve each question from the surrounding expression.

## Condition separators after a type

- Trap. A key path or an isolation specifier can outlive its part of a condition.
- Evidence. A trailing closure after `where` hid the forced attempt in the next operand. A call after a cast to an isolated function type disappeared.
- Rule. Release the subject at an outer comma, `in` or `where`. Keep member names and nested type arguments together.

## Conditions inside declarations and calls

- Trap. An initializer and its declaration can share a nesting depth.
- Evidence. A comma in a default argument hid the next call. In a localization argument it moved the key warning to the second condition.
- Rule. Let the active condition own its separators. Return to the outer list when the condition ends.

## Conditional members

- Trap. A compilation directive can continue a value through member access.
- Evidence. A postfix block turned a bare condition name into a call. A nested statement branch after a type alias hid the first free call.
- Rule. Keep the expression open through member branches. Reset the declaration role at the first statement of an ordinary branch.

## A member after a type annotation

- Trap. A type can end with the same token as a value before a compilation directive.
- Evidence. Swift accepted a local annotation followed by an inactive member and a call to `fatalError()` in the other branch. The check missed the call.
- Rule. A leading period can continue a value. After a declaration, start a statement branch even when its first token is a period.

## Alternate branches in a member chain

- Trap. The tokens after `#else` and a condition after `#elseif` have different prefixes.
- Evidence. A nested directive at either prefix hid two calls in a member initializer and made a bare condition look like a call.
- Rule. Carry the confirmed base into both kinds of alternate. Keep it through empty nested branches.

## Closures after optional components

- Trap. A run of question marks can be an operator or part of a key path.
- Evidence. A closure after an isolated type produced a false call in the next condition.
- Rule. Treat attached marks as path components. Treat separated marks as an operator with a new operand. Check a grouped path as a control.

## Conditional values and closure operands

- Trap. A brace can end one operand while its surrounding condition continues.
- Evidence. SwiftLint kept the forced attempt in a conditional value after a key path body. It also kept both operations after a closure that took another closure.
- Rule. Distinguish values from statements. Let the enclosing condition, argument list or binding own its comma. Pair each implicit member with a grouped operand and a direct body.

## Compact comparisons

- Trap. An operator can touch both operands.
- Evidence. Treating an attached comparison as a prefix hid a forced cast and a call.
- Rule. Check both operator boundaries.

## Faults in a reference tool

- Trap. A reference tool can lose a warning because its own parser rejects valid code.
- Evidence. Swift compiles a call whose first argument is a bare key path followed by `?? 1`. SwiftLint 0.65.1 reads the rest as unexpected text and misses a finding in the second argument. With parentheses around the key path it reports the finding.
- Rule. Read the rule documentation first. Then check that Swift compiles the input and compare the same input with a plain name. Report the finding when only the reference parser hides it.

## Contextual words as type names

- Trap. Swift accepts `nonisolated` as the name of a type, although it is also part of a specifier.
- Evidence. After an annotation with that name, a call on the next line lost its finding. SwiftLint reported a call with arguments there and missed a call without them.
- Rule. End the type at the line break. Check every contextual word that Swift accepts as a type name.

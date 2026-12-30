# RustSyntax

## Package memory

- Trap. Keeping token slices for every source retains all input strings and token buffers.
- Evidence. A 300-file scan peaked at 15.27 MB with package-wide storage and 2.57 MB with per-file visits.
- Rule. Finish the visit before reading the next source on each worker. Retain only the references needed to resolve imports.

## Syntax and policy

- Trap. Treating every word after a comma as a declaration flags generic type arguments.
- Evidence. The discriminant regression tests rejected Data in a nested type.
- Rule. Determine declaration context in RustSyntax. Apply spelling policy only to declaration events.

## Pattern context

- Trap. A leading bar can open a closure or start a match arm.
- Evidence. The checker rejected a qualified variant and a unit constructor in valid match arms. It missed a borrowed closure parameter.
- Rule. Distinguish type annotations from qualified paths. Check the context before the bar and look for an arm arrow before reporting a binding.

## Refutable patterns

- Trap. A constructor can look like a binding in a local declaration with a fallback.
- Evidence. The checker rejected None in both a direct pattern and a tuple. An assignment inside a closure also hid its parameter.
- Rule. Track delimiters when looking for a fallback or match arrow. Distinguish the end of a grouped pattern from assignment in an expression.

## Closure boundaries

- Trap. A later arm arrow or assignment can follow an unrelated closure.
- Evidence. A closure in a guard escaped the naming check. The checker also treated a constant after logical OR as a parameter.
- Rule. Identify the pattern before checking for closures. Distinguish a parameter list from adjacent operator bars.

## Group boundaries

- Trap. A trait implementation and a loop can both have a tuple after for.
- Evidence. A tuple implementation hid a closure in a later function. A semicolon in an array type hid a nested closure. Mismatched delimiters caused a slice panic.
- Rule. Pair delimiters before scanning patterns. Require the loop separator before marking the pattern. Skip whole groups when locating a closing bar.

## Generic arguments and annotations

- Trap. A comma in explicit generic arguments looks like a pattern separator.
- Evidence. Both a guard and the first argument of matches! hid a closure after a generic call. A return arrow also closed a generic bound too soon.
- Rule. Track angle depth separately in each delimiter group. Ignore the greater-than sign in a return arrow. End parameter patterns before their type annotations.

## Qualified paths and guards

- Trap. A path separator can look like the start of a type annotation. A guard can contain a block.
- Evidence. A qualified constructor produced a false naming error. A block in a guard hid the closure after it when the preceding arm omitted its comma.
- Rule. Check both sides of a colon. Locate a preceding block from its own arm arrow before looking for the next guard.

## Casts and block expressions

- Trap. A comparison after a cast can look like the start of generic arguments.
- Evidence. A less-than-or-equal comparison hid the separator in matches! A block used as a comparison operand also hid a closure in the next block.
- Rule. Read cast types from the cast keyword. Keep a comparison inside its expression. Track whether a control flow header expects an operand before classifying a block.

## Completed types and nested headers

- Trap. A pointer prefix and a multiplication operator use the same token.
- Evidence. A comparison after multiplication hid a pattern separator. An inner match body also hid a closure in the outer arm.
- Rule. Stop after the cast type unless the path continues. Confirm the closing angle before marking arguments. Count nested headers before selecting the end of an arm.

## Type boundaries in arms

- Trap. A generic type can end immediately before the body of a match expression.
- Evidence. A cast to a generic pointer hid the next pattern. A comma in a closure return type hid a naming violation.
- Rule. Use the same type scan for arm boundaries and generic commas. Treat a bare break in a condition separately from return and yield.

## Closure parameters inside expressions

- Trap. A comma can separate closure parameters inside a macro argument or a match expression.
- Evidence. A second closure inside matches! escaped the spelling check. A constant argument inside a parameter type ended an arm early.
- Rule. Locate complete closure parameter lists before classifying separators. Skip the parameter list when scanning the enclosing header.

## Leading bars in match arms

- Trap. A leading pattern bar and a bar in the next arm can look like a closure.
- Evidence. Two arms with leading bars caused a false naming error for None. Skipping a complete parameter list also missed a nested closure in a constant expression.
- Rule. Stop at the arm arrow. Visit nested groups independently and record each closing parameter bar.

## Statement position

- Trap. A bar following a closing brace can start a new statement.
- Evidence. A test treated a closure following a standalone block as a bitwise operation. A closure following a loop escaped the spelling check.
- Rule. Test bitwise operations in value position. Pair each case with a closure following a block statement.

## Complete statements

- Trap. A closing brace in a condition can precede the actual statement body.
- Evidence. A bitwise operation in a condition produced a naming error. A closure following a local function escaped the check.
- Rule. Walk forward from the statement start. Skip attributes and visibility before deciding whether the block ends an item, a statement or an operand.

## Qualified items and async blocks

- Trap. A function and a value expression can both start with async.
- Evidence. A qualified function hid its following closure. The compiler parsed a bar after an async block as a binary operator.
- Rule. Read qualifiers before classifying the item. Keep async blocks in expression position until a statement terminator.

## Array length expressions

- Trap. A semicolon inside brackets separates the length from the element.
- Evidence. A bitwise operation after a length block triggered a naming error. A closure in a compound length escaped a pattern check.
- Rule. Use the enclosing delimiter to identify the full length expression. Preserve statement boundaries inside nested blocks.

## Range endpoints and macro arguments

- Trap. A block can supply a range endpoint or the first operand of a macro argument.
- Evidence. The checker rejected a bitwise expression in a braced macro. A range with an unsafe endpoint hid a closure in the loop body.
- Rule. Distinguish the macro delimiter from a nested statement block. Check both an open range and an explicit endpoint before classifying the following brace.

## Range operators and initializers

- Trap. Removing whitespace before recognizing punctuation makes `1.. = n` look like an inclusive range.
- Evidence. The pattern scan crossed an initializer and hid the next closure parameter.
- Rule. Recognize contiguous range operators in the lexer. Keep the initializer separator as its own token when a gap precedes it.

## Ranges and pattern alternatives

- Trap. A bar after an open range can introduce a closure or separate two patterns.
- Evidence. A range pattern inside if let hid the next macro separator. A closure at a range endpoint hid a naming violation in a match body.
- Rule. Mark binding patterns before classifying parameter commas. Skip complete closure parameters when scanning a range endpoint.

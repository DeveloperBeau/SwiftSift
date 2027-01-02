# Lexer

## Comments in operators

- Trap. Slashes and stars can belong to operators or comments.
- Evidence. An operator immediately before a block comment must stop before the opening slash. A line comment must leave the carriage return untouched.
- Rule. Test for both comment delimiters before extending an operator.

## Raw strings

- Trap. A backslash opens an escape only at the delimiter depth of the active string.
- Evidence. A hash-delimited string can contain what looks like a plain interpolation. Removing its final hash produces an unterminated string.
- Rule. Match the hash count before interpreting an escape or ending a string.

## Adjacent raw quotes

- Trap. Three opening quotes do not always begin a multiline string.
- Evidence. SwiftParser reads a single quoted character in a raw string with three quotes and a hash on either side. Treating it as multiline can hide a following declaration.
- Rule. Require an immediate line break after three opening quotes in a raw multiline string.

## Unicode identifier limits

- Trap. The upper end of a documented range can differ from the active compiler.
- Evidence. Apple Swift 6.4.4 in Swift 6 mode accepts U+FFF8 and rejects U+FFF9 through U+FFFD at the start and end of a name.
- Rule. Keep disputed scalars separate so they cannot authorize an edit.

## Postfix operators

- Trap. The same adjacent bytes can form two kinds of operator.
- Evidence. SwiftParser reads a postfix `!` followed by assignment in `x!=1`. It reads one comparison operator in `x != 1`.
- Rule. Check the left boundary before extending an operator that starts with `!` or `?`. A trailing vertical tab or form feed leaves the mark attached even after a space. A byte order mark also leaves it attached. A nonbreaking space separates the operator despite a compiler warning.

## Script headers and raw identifiers

- Trap. A script header or raw identifier can contain string and comment delimiters.
- Evidence. A header containing a block comment opener can hide the next declaration. A quoted name containing two slashes can hide the rest of its line.
- Rule. Keep a leading script header in one comment token. Keep a complete backtick name in one word during selected checks. Reject it in declaration checks.

## Operators ending in a star

- Trap. A star followed by a slash resembles a stray comment terminator.
- Evidence. Swift accepts multiplication immediately before a line or block comment.
- Rule. Check for a comment opener at the slash before reporting an unexpected terminator.

## Errors after trivia

- Trap. Discarding a failed token stream loses the length of the accepted prefix.
- Evidence. An unclosed comment after a line comment with an emoji and CRLF starts at byte eight.
- Rule. Keep the start of the fragment before scanning it. Return that byte index on failure.

## Tuple indices and decimals

- Trap. Joining every pair of numbers around a period merges tuple indices.
- Evidence. SwiftParser keeps two indices in `value.0.1` and reads one literal after the range in `1...2.5`.
- Rule. Track the previous significant token. A member period prevents a decimal fraction. A range operator does not.

## Hexadecimal fractions

- Trap. The first letters of a member name can be hexadecimal digits.
- Evidence. SwiftParser reads a member in `0x1.description` and a single number in `0x1.dp2`.
- Rule. Require a complete binary exponent before taking the hexadecimal fraction.

## Pound macros and dollar names

- Trap. Punctuation can form part of a name in one context and a separate token in another.
- Evidence. SwiftParser groups `$0` and `#if`. It separates the pound sign from `file` in `#file`.
- Rule. Use name continuation rules for dollar words. Reserve the complete directive keywords before reading a macro name.

## Version arguments

- Trap. A decimal fraction and a platform version can look alike.
- Evidence. SwiftParser separates both components of `iOS 14.0` in an availability check and keeps `14.0` together in an expression.
- Rule. Track availability arguments separately. Reset that context before reading the next expression.

## Specialization targets

- Trap. A target name in a specialization attribute can contain its own argument labels.
- Evidence. SwiftParser separates `14.0` after the target `f(_:)` and keeps a later value of `1.2` whole.
- Rule. Count inner parentheses. Only a top-level availability label starts a version list.

## Argument names and labels

- Trap. A name can match an argument label without starting that argument.
- Evidence. SwiftParser separates the version after both `target: availability` and `target: availability(_:)`. The scanner used to lose the second label.
- Rule. Require the colon before entering a version list. Otherwise process the next token in the existing argument list.

## Interpolation boundaries

- Trap. Searching for a closing parenthesis can end an interpolation inside a comment or nested string.
- Evidence. A backtick name can contain a closing parenthesis. A directive can also appear in a real comment beside that name.
- Rule. Use the Swift scanner inside each interpolation. Count delimiters only on symbol tokens.

## Multiline layout

- Trap. Leading spaces can be either indentation or part of the string value.
- Evidence. SwiftParser excludes the closing indentation from each content line. Extra spaces and interior line breaks remain in the segment.
- Rule. Wait for the closing prefix before assigning the line ranges. Keep each layout range when checking an edit.

## Raw escape counts

- Trap. A syntax tree alone cannot prove that a delimited escape compiles.
- Evidence. SwiftParser accepted a raw newline escape with one surplus hash. The Swift compiler rejected it.
- Rule. Require matching counts for an active escape. Treat fewer hashes as text and reject a surplus.

## Quotes inside patterns

- Trap. A regex can contain three consecutive quotes.
- Evidence. SwiftParser keeps the quotes in one regex pattern. Treating them as a multiline string masked the error for a later directive.
- Rule. Check detached slashes before interpreting quotes inside a pattern. Keep the opening slash visible to the directive guard.

## Slash operators

- Trap. A binary operator can contain two slashes. A keyword can also name a member.
- Evidence. Swift 6 accepts a custom infix operator containing slashes after `x!` and `S().in`. The same slashes can delimit a pattern after `while`. The compiler treats a raw tab as a separator in a prefix expression followed by division.
- Rule. Track the previous operand and the full operator width. Keep the contexts for member names, postfix operators and `try?` separate. Reject unresolved slashes before they can hide an interpolation boundary.

## Delimiters in regex text

- Trap. A slash or comment opener in a pattern can look like a closing delimiter or a directive.
- Evidence. SwiftParser keeps a slash with too few hashes inside a pattern. It also keeps an escaped slash followed by a full hash run.
- Rule. Check both the backslash count and the opening hash count before closing the token.

## Tabs in patterns

- Trap. Multiline layout and a raw control in a single line have different meanings.
- Evidence. The Swift 6.4.4 compiler accepted leading tabs and multiline tabs. It rejected an internal tab after ordinary text in a single-line pattern. SwiftParser also diagnosed a leading single-line tab.
- Rule. Follow compiler acceptance for the leading layout. Keep the original bytes in the pattern token.

## Division as an argument

- Trap. A detached slash may name a function inside an interpolation.
- Evidence. Swift accepted `reduce(1, /)` in a string. Rejecting its slash prevented a real finding in the next interpolation.
- Rule. Check for a complete regex first. Accept an unresolved operator only at an argument boundary. Keep comments and the following delimiter available to the scanner.

## A name that starts with a combining mark

- Trap. A scalar that cannot start a valid name can still start a name during recovery.
- Evidence. SwiftParser returned one reference for a detached acute accent followed by `try`. SwiftLint found no forced attempt. Splitting the accent from the word exposed a false diagnostic.
- Rule. Group the mark with its identifier continuations when scanning for rules. Keep the declaration scan strict. Test a detached mark, an operator suffix and a space before the real keyword.

## Final raw continuations

- Trap. Quoted and raw multiline strings can treat the last escaped break differently.
- Evidence. Swift accepted a backslash and one matching hash before the final break of a raw string. It rejected a backslash in the same position in an ordinary string.
- Rule. Validate the opening hashes and indentation. Keep the raw escape, horizontal space, break and closing indentation together.

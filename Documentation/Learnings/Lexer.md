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
- Rule. Keep a leading script header in one comment token. Reject backtick identifiers before scanning their contents.

## Operators ending in a star

- Trap. A star followed by a slash resembles a stray comment terminator.
- Evidence. Swift accepts multiplication immediately before a line or block comment.
- Rule. Check for a comment opener at the slash before reporting an unexpected terminator.

## Errors after trivia

- Trap. Discarding a failed token stream loses the length of the accepted prefix.
- Evidence. An unclosed comment after a line comment with an emoji and CRLF starts at byte eight.
- Rule. Keep the start of the fragment before scanning it. Return that byte index on failure.

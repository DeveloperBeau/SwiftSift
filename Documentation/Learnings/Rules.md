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

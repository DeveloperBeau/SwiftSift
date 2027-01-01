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

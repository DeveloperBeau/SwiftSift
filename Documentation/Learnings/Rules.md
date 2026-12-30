# Rules

## Repeated imports

- Trap. A file-wide set reports imports separated by unrelated declarations.
- Evidence. The same name can appear on both sides of a conditional region. A canonical binding also ends an import block even though it has no finding.
- Rule. Clear the set on either boundary and report later imports without removing them.

## Spacing edits

- Trap. A search for assignment signs also finds comment text, raw strings and custom operators.
- Evidence. The mixed Unicode input contains five assignment-like fragments. Only two separators need edits.
- Rule. Check parsed separators only. Replace the entire separator in a single edit and preserve every surrounding byte.

# Edit safety

## Stale findings

- Trap. A correction can move the location of an unrelated warning.
- Evidence. Adding two spaces before a repeated import moves its module name from byte 33 to byte 35.
- Rule. Return findings from the verified revision.

## Stable spelling

- Trap. A second pass with no edits can still describe different syntax.
- Evidence. The inspector double returns an unchanged identifier as a literal in one test. Another case removes a declaration.
- Rule. Require equivalent non-whitespace tokens and declaration roles as well as an empty second edit list.

## Partial replacements

- Trap. A range around a single assignment sign can omit one or both surrounding gaps.
- Evidence. Four smaller ranges inside a separator with two spaces on each side still look like valid separators on their own.
- Rule. Check the bytes beside each range before applying edits.

## Moved declarations

- Trap. Equal token streams and declaration roles can hide a change of statement ownership.
- Evidence. The second inspection moves the first binding into a conditional region and keeps the last binding in place. The final suffix still matches.
- Rule. Compare the untouched bytes between declarations as well as the final suffix.

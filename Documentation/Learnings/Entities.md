# Entities

## Byte boundaries

- Trap. A byte offset can be inside the buffer and still split a Unicode scalar.
- Evidence. The first byte after the ASCII prefix in the test string starts a two-byte scalar. An empty span one byte later fails even though the end of the file is farther away.
- Rule. Check both endpoints against the source, including empty spans.

## Source revisions

- Trap. A valid span can select different text after a change.
- Evidence. The same byte range yields one accented letter in one buffer and two ASCII letters in another.
- Rule. Retain the original buffer for the lifetime of its findings and edits.

## Conditional boundaries

- Trap. Removing conditional imports can join two unrelated blocks.
- Evidence. The statement flow test retains a boundary even though the boundary has no source range.
- Rule. Pass an explicit boundary between unconditional regions.

## Shared replacement spelling

- Trap. A verifier and a producer can disagree about the allowed replacement.
- Evidence. The separator test fixes both the rule ID and the canonical spelling at their shared boundary.
- Rule. Keep both values with the separator and compare them with literal expectations in tests.

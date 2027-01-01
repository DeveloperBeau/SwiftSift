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

## Revised ranges

- Trap. Coordinates in two revisions look alike.
- Evidence. The same literal starts at byte two in an input and byte four after spacing changes.
- Rule. Return the final text and final findings together.

## Whitespace boundaries

- Trap. A scanner can group more whitespace than a statement accepts.
- Evidence. The parser rejects a vertical tab and a form feed even when classified as whitespace.
- Rule. Share the set of plain whitespace bytes between the parser and edit verification.

## Values and diagnostic text

- Trap. A message may contain a second byte index or none at all.
- Evidence. The failure test gives the reason its own byte number. A missing conditional terminator names no byte in its explanation.
- Rule. Pass a separate offset with the reason. Never recover coordinates from a message.

## Rule identities

- Trap. A qualified name, a diagnostic identifier and a displayed title can each use a different spelling.
- Evidence. The trailing newline check uses `lint/trailingNewline`, `trailing_newline` and `Trailing Newline`.
- Rule. Keep all three spellings on one value and reject a name from the wrong family.

## Lint severity

- Trap. A read-only rule can report an error or a warning.
- Evidence. The forced cast and forced try examples both report Error. The fallthrough example reports Warning.
- Rule. Keep the default severity with the rule identity. Decide whether to change the file separately.

## Regex delimiter roles

- Trap. The same slash can be an operator or part of an unambiguous delimiter.
- Evidence. A slash after an opening hash would make a marker inside a pattern look like a possible directive.
- Rule. Keep the four delimiter ranges distinct from symbol tokens. Check operator slashes separately.

## Selection and reports

- Trap. A setting key cannot always be reconstructed from the report.
- Evidence. A forced try uses forceTry in a profile and force_try in a diagnostic. The family prefix is present only in a selection.
- Rule. Resolve the qualified name on the rule itself. Keep the diagnostic name separate.

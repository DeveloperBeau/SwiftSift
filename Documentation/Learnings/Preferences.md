# Rule selection

## Conflicting defaults

- Trap. A formatter can reverse the linter's last correction on every pass.
- Evidence. Across the reference probes, ten collection cases alternated on a trailing comma and three multiline statements alternated on the opening brace position.
- Rule. Keep both names selected. Prefer the lint style on a tie and preserve a more specific user choice.

## Omitted rule lists

- Trap. Treating an empty list as missing turns a disabled family back on.
- Evidence. The formatter profile has an empty lint list. Omission selects 101 checks.
- Rule. Resolve each list separately and distinguish absence from an empty array.

## Rule identity

- Trap. A name alone cannot identify an operation.
- Evidence. Both families accept duplicateImports. Only the analyzer list accepts unusedImport.
- Rule. Keep a separate register and selection for each family.

## Error lines

- Trap. Consuming a line feed before rejecting an open string can point at the following line.
- Evidence. An unfinished setting on line three reported line four with LF and line three with CRLF. A repeated key with a multiline array pointed at its closing bracket.
- Rule. Reject the newline before advancing. Check each key before reading its value.

## Absent and invalid severity

- Trap. A missing rule setting and a missing field in a supplied option table can look the same.
- Evidence. An omitted forceTry inherits its default. An empty table produces a configuration warning in the reference. The Kodeco profile supplies a scalar warning.
- Rule. Preserve the distinction between missing, invalid and recognized levels. Resolve the setting independently of selection.

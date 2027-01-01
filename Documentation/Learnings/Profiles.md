# Style examples

## Copying a selection

- Trap. A list of active names can match the defaults while a commented option is misspelled.
- Evidence. The defaults select 213 names. Enabling the commented entries adds 212 more. A damaged entry fails only when it is read.
- Rule. Test the file as shipped and with all optional names enabled. Verify the levels separately with a source that triggers both checks.

## Shared inputs

- Trap. A source can satisfy the lint settings while failing the format settings.
- Evidence. Both Airbnb examples passed the selected lint rules. The formatter changed the count comparison and indentation.
- Rule. Record the check and rewrite results independently.

## Configuration scope

- Trap. Comparing two paths can exercise different include and exclude settings.
- Evidence. The control file lives in Sources. The contrasting file lives in Violations.
- Rule. Run each variant in a disposable copy at the same project-relative path.

## Omitted settings

- Trap. An omitted rule family can activate defaults in a combined check.
- Evidence. The Linter and Formatter profiles each describe only one tool. Applying both families would introduce rules outside the translation.
- Rule. Use an explicit empty rule list for the other family in a single-tool example.

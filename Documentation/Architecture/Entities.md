# Entities

Entities is a Rust library with no dependencies. It contains the source values that checks exchange. It performs no file access.

1. Create a Span with two UTF-8 byte offsets into one source buffer. The end is exclusive. Invalid or reversed boundaries return None. Empty spans represent insertion points.
2. A Token pairs a span with a TokenKind. The roles are word, whitespace, comment, literal, patternDelimiter, stringDelimiter, stringSegment, stringLayout, symbol and unknown. Read the spelling through the span. Preserve every byte, including unclassified text.
3. A Finding carries the rule ID, message and original span. An Edit carries the rule ID, original span and replacement text. An empty replacement deletes the selected bytes.
4. An Analysis holds ordered findings and proposed edits for one revision. A proposal carries no guarantee of safety.

Spans store offsets only. Text lookup checks the supplied buffer again. A different buffer can have valid offsets and different text. Keep the original revision alongside these values.

An AssignmentSeparator contains one assignment sign. It defines the assignment rule ID and the only allowed replacement text. The gaps on either side are both empty or both contain only spaces and horizontal tabs. A Statement identifies the separator of a simple binding or the name in a plain import. A boundary carries no span and separates unconditional regions. The statement flow test preserves these roles across an accented name.

Entities/tests/Behavior.rs checks invalid offsets, empty inputs and Unicode. Generated cases compare every byte pair against an independent list of scalar widths.

Entities/tests/Flow.rs checks exact token reconstruction and transfer from a finding to an edit.

An Inspection binds one token stream, statement list and analysis to the same input. A Revision holds the resulting bytes and their own diagnostic coordinates. The coordinate test checks these values against different revisions.

TokenKind defines plain whitespace for parsing and edit verification. It includes space, horizontal tab, carriage return and line feed. A test checks all 256 byte values. The lexer also recognizes vertical tab, form feed and null as whitespace. They cannot pass the parser.

SyntaxFailure carries the diagnostic reason and a zero-based byte offset in the inspected source. Its constructor adds the byte offset to the explanation. A caller can preserve a message that omits the offset by supplying both fields directly. The behavior tests include messages that already contain numbers.

## Boundary values

BoundaryRule distinguishes the qualified selection name from the diagnostic identifier and optional lint title.
Two rules check the start or end of a file. Two apply formatter line ending conventions.
The [rule register](Rules.md) lists the names. The name tests insert characters at every position and swap families.

Token.validate requires consecutive nonempty spans over the entire source.
It checks plain whitespace for each token with that role.
The tests cover gaps, overlaps, empty runs, incomplete coverage and every ASCII byte.

A string delimiter keeps quote marks, raw hash runs and interpolation escapes distinct.
A segment carries content. Layout covers framing line breaks, stripped indentation and line continuations.
All three roles keep their exact source bytes.
Token.mayStartRegex checks each slash in an operator for a following byte other than plain whitespace.
A patternDelimiter marks a slash or hash run in a hash-delimited regex. It cannot open a bare pattern.
The tests cover multiple slashes, multibyte prefixes, mismatched buffers and all token roles.

## Read-only lint checks

DiagnosticRule names a rule that has no automatic correction.
It maps each qualified selection to its stable report identifier, title and default severity.
The diagnostic rule tests interleave valid names, misspellings, other families and generated insertions.
See the [rule register](Rules.md) for the supported selections.

## Qualified names

BoundaryRule and DiagnosticRule each enumerate their executable cases in a fixed order.
Each case owns its qualified selection name. Name lookup compares the entire spelling.
Tests check both orders, every name, source identifiers, wrong families, truncations and single-character insertions or deletions.

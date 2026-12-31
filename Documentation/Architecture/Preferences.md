# Rule selection

Preferences is a domain library. It has no dependencies or file access.
Selection resolves a supplied schema 1 document or the built-in selections.
The [command](CLI.md) reads the file and presents the result.

1. Read the native TOML subset into typed values. Reject incomplete syntax and repeated keys or tables.
2. Require schema 1 in an explicit file. Check the table names, selection fields, path lists and conflict settings.
3. Resolve the three lists independently against the [name register](../../Preferences/src/Registry.rs).
4. Record a preference for each shared decision with both names selected. Preserve both names for cases outside the overlap.

## Name register

The register pairs a configuration name with its default state.
The [reference inventory](../../Examples/RuleLab/Sources/RuleLab/Inventory.txt) is separate from the product.
The registration counts include eight deprecated formatter spellings. The selection preserves the spelling supplied.
A listed name has no guarantee of native execution.

| List | Registered | Selected by default |
| --- | ---: | ---: |
| lint.rules | 251 | 101 |
| lint.analyze | 5 | 0 |
| format.rules | 169 | 112 |

An omitted list inherits its own defaults. An empty array opts out.
A supplied list replaces that family. Unknown names, duplicates within a list and analyzer names in the lint list fail.
Names are case-sensitive. The two families can both select duplicateImports.

## Shared decisions

An explicit style setting takes priority over an explicit rule list. An explicit list takes priority over inherited rules.
A tie gives the lint rule priority. A severity alone has no effect on style.
A preference identifies the first rule to consult when two policies disagree. It does not suppress either name.

| Decision | Lint name and settings | Format name and settings |
| --- | --- | --- |
| Collection commas | trailingComma with mandatoryComma | trailingCommas with trailingCommas |
| Multiline opening braces | openingBrace with ignoreMultilineTypeHeaders, ignoreMultilineStatementConditions or ignoreMultilineFunctionSignatures | wrapMultilineStatementBraces with allman |

The four lint options and allman are booleans.
The formatter accepts always, never, collections-only or multi-element-lists for trailingCommas.
Both lint rules accept warning or error, alone or as a severity field.

## Simple lint severities

Selection keeps simple severity results only for registered lint keys. It drops the raw settings after resolution.
Look up a rule by its exact native key, without the family prefix.
Use this lookup only for rules with a single severity setting. A lookup does not require a selected rule or a matching path.

| Setting | Result |
| --- | --- |
| Absent or unregistered key | inherited |
| A string equal to warning or error, ignoring ASCII case | warning or error |
| An inline table | Read the exact severity field. Ignore other fields. |
| Missing field in a supplied table, another type or an unknown level | invalid |

Lookup preserves leading and trailing spaces. It leaves the selected names and the output of `sift rules` unchanged.
For an explicit lint check, the [command](CLI.md) uses the level to report findings and select the exit status.
The two shared style decisions still require lowercase severity strings during resolution.

## Input limits

| Input | Accepted form |
| --- | --- |
| Document | UTF-8 up to one MiB after reading. LF or CRLF. Hash comments outside strings. |
| Root | Only the integer schema field |
| Tables | lint, format, lint.settings, format.settings and patterns followed by a dot and a name |
| Family fields | rules, included and excluded. The lint table also accepts analyze and a positive integer indentation. |
| Paths | Arrays of nonempty strings without control characters |
| Key | A bare or single-line quoted component up to 128 bytes after decoding. No embedded dot or control character. |
| Rule name | Up to 100 ASCII letters and digits |
| Value | Single-line basic or literal string, signed decimal integer, boolean, array or inline table |
| Complexity | Up to 16384 table headers and values together. The outer value has depth zero. Children can reach depth 16. |

The reader supports multiline arrays, trailing commas in arrays, common string escapes and Unicode scalar escapes.
It rejects multiline strings, dates, floating point numbers, dotted field keys and arrays of tables.
It parses pattern bodies and other settings as data. The rule list does not validate their semantics or filter source paths.

## Tests

Reader tests check decoded scalars, integer limits and keys. Register tests check order and counts.
Behavior tests interleave complete profiles, bad options and unknown names.
They cover the preference matrix, generated escapes, byte substitutions and size boundaries.
Inline tables and arrays share a depth limit. Tests check error lines with LF and CRLF.
The CLI tests check the file boundary, output order, errors and flushing.
Tests reject formatter-only and analyzer keys as sources of lint severity.
They vary every ASCII case of warning and error for simple lint checks. They insert a scalar at every boundary of an inline level. They check both forms with spaces on either side.
They check padded keys in both the document and the lookup.

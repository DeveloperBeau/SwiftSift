# Swift examples

## RuleLab

Open [Package.swift](RuleLab/Package.swift) in Xcode or use Swift 6 from this folder.

```sh
cd RuleLab
swift test
swift run RuleLab verify
swift run RuleLab list
swift run RuleLab input lint/force_cast
swift run RuleLab diagnostics lint/force_cast
swift run RuleLab fixed lint/duplicate_imports
swift run RuleLab options format/wrap
swift run RuleLab control format/spaceAroundOperators
```

[Cases.json](RuleLab/Sources/RuleLab/Cases.json) stores Swift as data.
This preserves CRLF, tabs, trailing spaces and missing final newlines.
Every input, control and captured lint fix passed a separate Swift 6.4.4 parse check.
Some examples refer to undeclared symbols or require conflicting settings. They are not type-checked together.

| Reference | Entries | Coverage in this capture |
| --- | ---: | --- |
| SwiftLint 0.65.1 | 256 | All listed rules, including 94 corrections, five analyzer cases and one custom rule |
| SwiftFormat 0.64.8 | 169 | All listed names, including eight deprecated spellings |

Every case has a triggering input, a clean control, settings, ordered JSON diagnostics and the expected check status.
Each lint correction has separate expected bytes. A reporting rule preserves its input.
The formatter control is the exact result of both passes.
The one input named Bad Name.swift uses Test.swift for its control.
The analyzer cases used compile commands and the macOS SDK.

## Compare a result

Run the following commands inside RuleLab.

```sh
printf 'let x = 1\n' | swift run RuleLab compareFix format/linebreakAtEndOfFile
printf '[]' | swift run RuleLab compareControlDiagnostics lint/force_cast
swift run RuleLab status lint/force_cast
```

| Command | Result |
| --- | --- |
| list, verify | List keys or validate the inventory and aggregate counts |
| input, control, fixed | Print exact bytes for the triggering source, clean source or correction |
| options, diagnostics, status | Print the settings, findings or exit status of the triggering check |
| expected, compare, compareControl | Use diagnostics for lint and bytes for format |
| compareDiagnostics, compareControlDiagnostics | Check ordered findings for the input or its clean control |
| compareFix, compareControlFix | Check the correction or unchanged control |

Comparisons read up to one MiB from standard input.
Use an ordered JSON array for diagnostics. Verify each file path before removing the file field.
Keep all other fields, including missing columns expressed as null.
A clean check expects an empty array and status zero.
The comparator returns 0 for a match, 1 for a mismatch and 2 for misuse or invalid input.
Check the tool status separately with the recorded status.

The [inventory](RuleLab/Sources/RuleLab/Inventory.txt) records the rule key, default state, correction support, analyzer flag, SourceKit flag, reported identifier and options.
The two rule listings were checked independently of the fixture IDs.
The suite works offline and never runs the upstream tools.
A verified inventory establishes coverage of the listed names. It does not establish SwiftSift compatibility with every setting or workflow.

See [third-party notices](NOTICES.md) for the example licenses.

# Swift examples

## Configuration files

Start with [two spaces](Configuration/Minimal.toml) or [tabs](Configuration/Tabs.toml).
Both examples pair warning and error levels with line limits.
The [full selection](Configuration/Defaults.toml) lists every name with the defaults enabled.
See the [configuration guide](Configuration/README.md) for commands and current support.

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

## Audit real commands

Run these commands from the repository root with Swift 6 on macOS 13 or later.
Sift runs independently. It currently returns a difference for the full catalog.

```sh
cargo build --release --locked --offline --bin sift
swift build --package-path Examples/RuleLab -c release
lab=Examples/RuleLab/.build/release/RuleLab
"$lab" auditSift "$PWD/target/release/sift" > target/sift.json
```

The optional reference check requires SwiftLint 0.65.1, SwiftFormat 0.64.8 and the macOS SDK.
It does not download anything. Use only trusted binaries.

```sh
"$lab" auditReferences "$(command -v swiftlint)" "$(command -v swiftformat)" "$(xcrun --sdk macosx --show-sdk-path)" > target/references.json
```

Append one reference key before the redirection to select a pair.

```sh
"$lab" auditSift "$PWD/target/release/sift" lint/trailing_newline
"$lab" auditSift "$PWD/target/release/sift" format/linebreaks
```

The audit selects the corresponding Sift name for the check and both fixes.
For example, `lint/trailing_newline` becomes `lint/trailingNewline`.
An unsupported check is a difference. Extra settings and analyzer context that Sift cannot apply also prevent a match.
Read the [audit guide](../Documentation/SwiftSift.docc/RuleLab.md) before interpreting results.

## Benchmark local executables

Use the same reference versions as the audit and start at the repository root.

```sh
cargo build --release --locked --offline --bin sift
swift build --package-path Examples/RuleLab -c release
lab=Examples/RuleLab/.build/release/RuleLab
"$lab" benchmark "$PWD/target/release/sift" "$(command -v swiftlint)" "$(command -v swiftformat)" > target/benchmark.json
```

The full matrix includes a diagnostic case where Sift currently differs.
A completed comparison with differences returns 1 and omits the ratio on the affected rows.
Read the [workload register and measurement guide](../Documentation/SwiftSift.docc/Compatibility.md) for details.

## Standalone projects

Open a Package.swift in Xcode or run these commands from the repository root.

```sh
swift test --package-path Examples/Airbnb
swift test --package-path Examples/Kodeco
swift test --package-path Examples/Infinum
swift test --package-path Examples/Linter
swift test --package-path Examples/Formatter
```

Each package has a library in Sources and a comparison target in Violations.
Both versions of the inventory query run against the same inputs.
The tests check the behavior of the Swift code. The translated settings are reference examples.
From the repository root, run `sift rules --config Examples/Airbnb/.swiftsift.toml` to list a profile.
The list command reads the native translation. It does not apply the selected checks to Swift files.
For an explicit lint rule, see [applying a severity](../Documentation/SwiftSift.docc/Profiles.md).
The Kodeco example sets `forceTry` and `forceCast` to warning.

| Profile | Published settings used for translation | Example difference |
| --- | --- | --- |
| [Airbnb](Airbnb/.swiftsift.toml) | [Linter and formatter](https://github.com/airbnb/swift/tree/fc42fb569ed465de95c963dda82376ad92be4bfd/Sources/AirbnbSwiftFormatTool) | 11 lint and 107 format rules. The formatter uses two spaces and changes the count comparison to isEmpty. The linter accepts both samples. |
| [Kodeco](Kodeco/.swiftsift.toml) | [Swift style guide](https://github.com/kodecocodes/swift-style-guide/blob/e6d4eda9b00f015f137dd253b53895af3fa426f7/com.raywenderlich.swiftlint.yml) | 135 lint rules and one analyzer rule. The input triggers emptyCount once and indentationWidth twice. |
| [Infinum](Infinum/.swiftsift.toml) | [Swift style guide](https://github.com/infinum/swift-style-guide/blob/5f8c294b5bb6b19a478611dcb6d95f2a22fe3e6b/.swiftlint.yml) | 133 lint rules and two analyzer rules. The input triggers emptyCount. The warning and error line limits are 150 and 250. |
| [Linter](Linter/.swiftsift.toml) | [SwiftLint project](https://github.com/realm/SwiftLint/blob/baf97e1b3d44dac74eecd15f8fa39ec45b996ad0/.swiftlint.yml) | 216 lint rules and two analyzer rules. The input triggers emptyCount. |
| [Formatter](Formatter/.swiftsift.toml) | [SwiftFormat project](https://github.com/swiftformat/SwiftFormat/blob/907437ed88aae927eb2c29b9aeeeb203b5ae40ef/.swiftformat) | 114 format rules. The formatter preserves four spaces and replaces the count comparison. |

Use Sources/Inventory/Inventory.swift as the clean sample.
To compare a violation under the same path filters, substitute Violations/Inventory.swift in a disposable copy.
The table describes checks run with the pinned reference binaries. Analyzer settings require their own compiler inputs.

The Airbnb revision predates settings unavailable in the pinned formatter. Kodeco exclusions are relative to the package.
Infinum uses an original diagnostic message for inferred initializers. Its rule selection and limits describe observed settings.
The Linter example uses Sources for its sample path in place of Source. The formatter-only example disables lint and analyzer rules.
The lint-only profiles set the format rule list to an empty array.

## Reading a translation

The first example below shows a small selection of settings from Kodeco. The full file lists every selected rule.

```toml
schema = 1

[lint]
rules = ["emptyCount", "forceCast", "indentationWidth"]
analyze = ["unusedImport"]
excluded = ["Carthage", "Pods", "DerivedData"]

[lint.settings]
forceCast = "warning"
indentationWidth = { indentationWidth = 2 }
```

The following excerpt expresses a subset of the Airbnb formatting choices.

```toml
schema = 1

[format]
rules = ["indent", "isEmpty", "wrap"]

[format.settings]
indent = 2
maxWidth = 130
wrapArguments = "before-first"
```

| Source setting | Native representation |
| --- | --- |
| only_rules, opt_in_rules and disabled_rules | Resolve against the captured defaults once and write the final lint.rules list. |
| analyzer_rules | List semantic checks in lint.analyze. |
| line_length.warning | Set lint.settings.lineLength.warning. |
| custom_rules | Store each regular expression, message and scope under patterns. |
| --rules, --enable and --disable | Store the resulting format.rules list. |
| --indent, --max-width and --wrap-arguments | Set format.settings.indent, maxWidth and wrapArguments. |

Keep the two rule families separate when their names overlap. An explicit empty list disables a family in these examples. For a manual translation, use the pinned defaults for omitted settings. Prefer the SwiftLint default when two defaults conflict. See [notices](NOTICES.md) for attribution.

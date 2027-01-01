# Sift configuration examples

Copy one file into your project or pass its path directly with `--config`.
The default file name in these examples is `.swiftsift.toml`. The command does not search for it.

| Profile | Indent | Tab width | Warn above | Error above | Wrap target |
| --- | --- | --- | --- | --- | --- |
| [Minimal.toml](Minimal.toml) | Two spaces | 4 | 120 | 160 | 120 |
| [Tabs.toml](Tabs.toml) | One tab | 4 | 120 | 160 | 120 |
| [Defaults.toml](Defaults.toml) | Four spaces | Unspecified | 120 | 200 | None |

**Current support.** The command reads the selections and applies the severity for an explicit supported lint check.
Indentation, tab width, line length and wrapping are shown for configuration. The command does not enforce them yet.
See the [runnable checks](../../Documentation/SwiftSift.docc/CheckAndFix.md).

## Try a warning and an error

From the repository root, run these commands separately after [installation](../../Documentation/Installation.md).

```sh
cp -n Examples/Configuration/Minimal.toml .swiftsift.toml
./target/release/sift rules --config .swiftsift.toml
printf 'let count = value as! Int' > target/Profile.swift
./target/release/sift check --rule lint/forceCast --config .swiftsift.toml -- target/Profile.swift
./target/release/sift check --rule lint/trailingNewline --config .swiftsift.toml -- target/Profile.swift
```

The copy leaves an existing profile alone. To test a particular example, use its path directly.
The source intentionally ends without a newline. Both checks preserve its bytes.

| Rule | Minimal and Tabs | Defaults |
| --- | --- | --- |
| `lint/forceCast` | Warning, exit 0 | Error, exit 2 |
| `lint/trailingNewline` | Error, exit 2 | Warning, exit 0 |

The default reporter uses Xcode's file, line and column format.
Use `--reporter json` with `check` for structured output.

## Edit a profile

- **Choose rules.** An omitted list follows the built-in selection. A supplied list replaces that family. An empty list turns the family off.
- **Pin defaults.** The full example lists 251 lint names, five analyzer names and 169 format names. It selects 101 lint and 112 format rules. Uncomment a name to select it. Keep its comma and quotes.
- **Set a level.** Under `[lint.settings]`, use `forceCast = "warning"` or `forceCast = "error"`. A level alone does not add a name to a list.
- **Choose indentation.** Under `[format.settings]`, use `indent = 2` for two spaces or `indent = "tab"` for one tab. The spaces example also selects the matching `indentationWidth` check.
- **Describe tabs.** Use `tabWidth = 4` for tab stops four columns apart. One tab is still one character. The editor controls its display.
- **Separate reporting from wrapping.** In `[lint.settings]`, `lineLength = { warning = 120, error = 160 }` describes two thresholds. In `[format.settings]`, `maxWidth = 120` describes where the formatter should wrap. Use `"none"` for no wrapping limit.

Run `sift rules --config .swiftsift.toml` after editing. This checks the syntax and rule names.
It does not validate every style option. Explicit checks run one named rule on the supplied paths.
Read the [DocC guide](../../Documentation/SwiftSift.docc/Profiles.md) for precedence and translated profiles.

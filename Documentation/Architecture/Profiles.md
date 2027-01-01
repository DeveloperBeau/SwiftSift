# Style examples

## Native examples

The [configuration examples](../../Examples/Configuration/README.md) use the same schema as the standalone projects.
The complete file lists every registered name. A comment keeps a disabled name outside the parsed array.
The short profiles select a small set of lint and formatting rules.
They demonstrate the distinction between indentation, tab width, lint thresholds and wrapping.

The [profile reader](Preferences.md) resolves each list and reports unknown names.
The [command](CLI.md) applies the supplied levels to the selected lint check.
Listing a style rule does not execute it.

The Preferences tests embed the three files at compile time.
They compare both the full example and the built-in lists with the captured RuleLab inventory.
They verify that every commented name can be enabled.
They check the values in each settings table and damage names under both LF and CRLF.
The command tests use file doubles to check exact output, status and source preservation.

## Standalone packages

The [profile register](../../Examples/README.md) links each standalone package to the published settings used for its translation.
Each package has its own SwiftPM manifest, native configuration example and tests.
It depends only on Swift and its testing library.

1. The Inventory target exports a query that checks whether a list contains an item.
2. The Before target builds a version that uses a count comparison. The library product excludes this target.
3. The tests run both variants against independent expected values. Empty strings are items. An empty list has no items.

Each configuration lists rules by family and keeps analyzer settings separate.
The TOML samples describe the profiles. Compilation does not apply those settings.
Compare the source pair under the same file name when auditing filters or indentation.

The packages repeat the two small Swift targets and tests so each example builds on its own.
The input and expected behavior stay the same across styles.

## Shared project settings

The Linter profile selects 216 lint rules and two analyzer rules. It scopes the sample to the Sources folder.
The Formatter profile selects 114 formatter rules. It uses four spaces and preserves the clean sample on a repeat pass.
Each profile disables the other family with an empty rule list.

# Style examples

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

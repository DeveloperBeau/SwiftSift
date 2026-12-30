# Read translated settings

Compare team styles without adding a runtime dependency on a reference tool.

## Overview

### Choose a project

Open a package inside `Examples`.
The clean version is in `Sources/Inventory/Inventory.swift`.
The comparison target uses `Violations/Inventory.swift`.
The tests check that both versions agree on empty lists, empty strings and nonempty input.

| Example | What to inspect |
| --- | --- |
| Airbnb | Two-space indentation and conversion of the count comparison to isEmpty |
| Kodeco | Two indentation warnings and an emptyCount error on the contrasting file |
| Infinum | A four-space example and line limits of 150 and 250 |
| Linter | The project-style lint selection and path filters |
| Formatter | A formatter-only profile with four-space indentation |

Each package has a `.swiftsift.toml` example.
These settings are translations. Building a package does not lint it.

### Inspect a native selection

Run the following commands from the repository root after <doc:Install>.

```sh
./target/release/sift rules
./target/release/sift rules --config Examples/Kodeco/.swiftsift.toml
```

The first command uses the built-in selections. It does not search for a file.
The second reads only the supplied profile.
Look for lines such as `lint/emptyCount` and `analyze/unusedImport`.
A successful listing returns 0. An unreadable file, bad selection or unsupported syntax returns 2.
The list shows configuration choices. The check and fix commands do not load this profile.
Choose one available boundary check with the rule option in <doc:CheckAndFix>.

The default selection includes 101 lint checks and 112 formatting rules.
Each omitted family inherits the corresponding SwiftLint 0.65.1 or SwiftFormat 0.64.8 selection.
An analyzer requires explicit selection.

When the two defaults disagree on collection commas or multiline braces, Sift lists the lint rule first in a preference line.
An explicit list outranks an inherited selection. An explicit style setting outranks either list.
The lint style wins a tie. A preference only applies where both rules address the same decision.

For example, use this file to give the formatter a specific preference for collections.

```toml
schema = 1

[format.settings]
trailingCommas = "collections-only"
```

The report includes `prefer trailingCommas over trailingComma`.
The list command does not evaluate custom patterns, match paths or validate unrelated option values.
Use UTF-8 with simple tables, strings, decimal integers, booleans, arrays and inline tables.
The reader accepts up to one MiB of configuration text.

### Translate a selection

Resolve the source tool's enabled and disabled lists against the recorded version once.
Write the resulting native rule names under the corresponding family.
Keep semantic rules in the analyze list and carry over the source and exclusion paths.
Preserve custom diagnostic identifiers and regular expressions.

```toml
schema = 1

[lint]
rules = ["emptyCount", "forceCast", "indentationWidth"]
analyze = ["unusedImport"]

[lint.settings]
forceCast = "warning"
indentationWidth = { indentationWidth = 2 }

[format]
rules = []
```

This excerpt selects a subset of the Kodeco checks.
Use the full file to inspect every translated setting.
An empty rule list expresses an intentional opt-out.
Keep an explicit preference when a team's policy differs from a default.

### Validate a translation

1. Use the same relative source path for both versions in a disposable project.
2. Compare lint findings on the input and on the clean control.
3. For formatting, compare exact bytes and run the formatter a second time.
4. Verify that the test suite still passes for the rewritten source.
5. Check the compiler arguments for any analyzer rules separately.

# Choose a configuration

Start with a native profile, change lint levels or compare translated team styles.

## Overview

### Start with one file

Use the files in `Examples/Configuration` from the repository root.
The command accepts any file name. It reads only the path you pass.

| File | Selections | Style |
| --- | --- | --- |
| `Defaults.toml` | All 425 names with the built-in choices enabled | Four spaces. Lint thresholds of 120 and 200. No wrapping limit. |
| `Minimal.toml` | Four lint rules and two formatting rules | Two spaces per level. Tab width of four. Wrap at 120. |
| `Tabs.toml` | Three lint rules and two formatting rules | One tab per level. Tab width of four. Wrap at 120. |

The two short profiles apply a warning to a forced cast and an error to a missing final newline.
They also describe a line length warning above 120 and an error above 160.
The style values are examples. The current command lists these rules but cannot check indentation, enforce line limits or reflow code.

```sh
cp -n Examples/Configuration/Minimal.toml .swiftsift.toml
./target/release/sift rules --config .swiftsift.toml
printf 'let count = value as! Int' > target/Profile.swift
./target/release/sift check --config .swiftsift.toml --rule lint/forceCast -- target/Profile.swift
./target/release/sift check --config .swiftsift.toml --rule lint/trailingNewline -- target/Profile.swift
```

Run each command separately. The first check returns 0. The second returns 2.
The copy preserves an existing file. To try an example unchanged, pass its original path instead.

### Change indentation and line limits

The two settings tables describe different decisions.
The lint table holds reporting thresholds. The formatter table holds the wrapping target.

```toml
schema = 1

[lint.settings]
lineLength = { warning = 120, error = 160 }

[format.settings]
indent = "tab"
tabWidth = 4
maxWidth = 120
```

Use an integer such as `indent = 2` for spaces. A tab remains a single character.
The tab width describes the distance between tab stops. It does not set the number of tabs or change Xcode preferences.
Use `maxWidth = "none"` to express no wrapping limit. Changing the wrapping target leaves both lint thresholds alone.

To follow new defaults, omit the rule lists. To freeze the selection, start with `Defaults.toml`.
Remove the comment mark before one quoted entry to enable it in its family.
Keep each name in its original list. Repeating a name in the same list fails validation.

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
The list shows configuration choices. Only the checks in <doc:CheckAndFix> can run on their own.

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

### Apply a severity

Pass one native profile to a selected lint check. Supply a readable regular file.
Keep it separate from the source files. Do not use a symbolic link as the final path component.
Sift does not search parent directories or read a SwiftLint or SwiftFormat configuration.

```sh
printf 'let count = value as! Int\n' > target/Cast.swift
./target/release/sift check --rule lint/forceCast --config Examples/Kodeco/.swiftsift.toml -- target/Cast.swift
./target/release/sift check --rule lint/forceCast -- target/Cast.swift
```

The first call reports a warning and returns 0. The second reports an error and returns 2.
The same setting applies to Xcode and JSON output. The following example shows both accepted forms.

```toml
schema = 1

[lint.settings]
forceCast = "warning"
forceTry = { severity = "warning" }
fallthrough = "error"
xctfailMessage = "error"
leadingWhitespace = "warning"
trailingNewline = "error"
```

| Profile key | Default | Correction |
| --- | --- | --- |
| forceCast | error | None |
| forceTry | error | None |
| fallthrough | warning | None |
| legacyRandom | warning | None |
| legacyUigraphicsFunction | warning | None |
| xctfailMessage | warning | None |
| fatalErrorMessage | warning | None |
| discouragedAssert | warning | None |
| nslocalizedstringKey | warning | None |
| nslocalizedstringRequireBundle | warning | None |
| leadingWhitespace | warning | Remove leading whitespace |
| trailingNewline | warning | Keep one complete ending |

The keys are case sensitive. A level can use any ASCII case. Extra spaces inside a level are significant.
A table needs a direct severity field. Other fields in that table are ignored.
An omitted entry keeps its default. An invalid level on any of these checks writes one warning to standard error and uses the default.
Sift ignores unknown rule keys in `lint.settings`. It checks simple levels only for supported lint rules.
Malformed TOML, a missing file or an invalid selection stops the command before checking files.

An explicit rule and paths override the lists, inclusions and exclusions for this call.
The command does not run the rest of the profile. It rejects the config option with declaration or format checks.
A fix accepts the same profile. A severity changes reporting and status. It cannot enable a new correction.
Use different files for the profile and source. A path alias discovered during a batch can fail after earlier writes.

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

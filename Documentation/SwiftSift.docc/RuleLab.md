# Compare a Swift rule

Inspect the source and evidence for one reference behavior without installing a second linter.

## Overview

### Find a rule

From the SwiftSift root, open `Examples/RuleLab/Package.swift` in Xcode or run the following commands.

```sh
cd Examples/RuleLab
swift test
swift run RuleLab verify
swift run RuleLab list
```

The inventory has 256 entries for SwiftLint 0.65.1 and 169 for SwiftFormat 0.64.8.
Keep the family prefix. The two tools can use similar names for different operations.

### Inspect a report

```sh
swift run RuleLab input lint/force_cast
swift run RuleLab diagnostics lint/force_cast
swift run RuleLab status lint/force_cast
swift run RuleLab control lint/force_cast
```

The trigger is an unconditional cast. The control uses a conditional cast.
SwiftLint reports an error at line 1, character 12.
It exits with status 2 for this check. A clean control produces an empty array and status zero.

A check result includes the rule ID, type, severity, location and reason when those fields exist.
Compare every file path to the input file before removing the file field.
Pass the remaining ordered array to `compareDiagnostics`.
Sorting the array would hide an ordering error.

### Inspect a correction

```sh
swift run RuleLab input lint/duplicate_imports
swift run RuleLab fixed lint/duplicate_imports
swift run RuleLab control lint/duplicate_imports
swift run RuleLab options format/wrap
printf 'let x = 1\n' | swift run RuleLab compareFix format/linebreakAtEndOfFile
```

A lint correction can be different from the clean control.
A formatter correction must match the control byte for byte.
A second pass must preserve the result. Check the clean case independently.
A comparison returns 1 for a difference and 2 for malformed input or invalid arguments.
Limit the candidate stream to one MiB.

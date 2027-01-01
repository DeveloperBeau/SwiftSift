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

### Audit Sift without the reference tools

Return to the repository root. Use Swift 6 on macOS 13 or later.
Run the following commands individually.

```sh
cargo build --release --locked --offline --bin sift
swift build --package-path Examples/RuleLab -c release
lab=Examples/RuleLab/.build/release/RuleLab
"$lab" auditSift "$PWD/target/release/sift" > target/sift.json
```

The audit checks a temporary copy and fixes a separate copy.
It runs a second fix on the actual first result.
Each call selects the native rule. The check requests a JSON report.
The full catalog includes rules that Sift cannot run yet. Expect status 1 and inspect the differences.

Try one supported pair. Use the reference name for RuleLab.

```sh
"$lab" auditSift "$PWD/target/release/sift" lint/trailing_newline
```

This pair returns 0 when both the warning and the clean control match.
RuleLab passes `--rule lint/trailingNewline` to Sift.
Use the native name with <doc:CheckAndFix>.
Analyzer entries use the analyze family in Sift and keep their lint key in the report.

### Audit the reference tools

Install SwiftLint 0.65.1 and SwiftFormat 0.64.8 separately for this optional check.
Use trusted executables on your command search path and a working macOS SDK.
Keep the shell variable from the previous example.

```sh
"$lab" auditReferences "$(command -v swiftlint)" "$(command -v swiftformat)" "$(xcrun --sdk macosx --show-sdk-path)" > target/references.json
```

Append a rule key before redirecting output to limit the check.

```sh
"$lab" auditSift "$PWD/target/release/sift" format/spaceAroundOperators
```

Each audit writes a JSON document to standard output.
Status 0 means every selected pair matched. Status 1 means a completed audit found differences.
Status 2 means the audit failed. Discard a partial report.
An executable must be given by its absolute path. The audit starts it directly with a 30 second deadline for each command.
Each source and output stream has a one MiB limit.

### Read an audit

The tools array records versions and executable sizes in bytes.
Compare matchingPairs with pairs. The two sources in each pair must both match.

The failedSiftChecks count distinguishes failed Sift checks from reported lint errors.
RuleLab accepts status 2 as a lint error only when the trigger expects that status.
The audit requires the exact findings, matching input path, unchanged source and an empty error stream.
A check returning 2 with a missing finding or an unexpected error message counts as a failure.

The missedTriggers count records missing findings.
The matchingCorrectionBytes count covers the first correction alone.
A matching correction can still fail a second pass.

Read each results entry by identifier and control.
Check the three exit statuses and the differences array.
A wrongFile entry means the diagnostic lacked an exact path to the trial input.
An untestedSettings entry means the native command did not apply extra options or analyzer context.
The audit compares the formatter examples at the reference baseline of Swift 6.0.
A match on those examples does not verify a version switch or any additional setting.
A checkWrote entry means the read-only command changed source bytes.
A correction difference compares the first output with the expected bytes.
An unstable entry compares the second output with the actual first result.

The reference formatter audit fixes Swift dictionary iteration order for reproducible diagnostics.
Its line reports can vary between processes without that setting.
The timing fields describe individual calls. Use a repeated benchmark for performance comparisons.

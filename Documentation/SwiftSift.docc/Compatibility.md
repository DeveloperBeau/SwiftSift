# Interpret comparison results

Distinguish an example that exercises a rule from support for that rule in Sift.

## Overview

### Count a match

A rule needs a triggering input and a clean control.
Check the diagnostic fields and order, status, corrected bytes and a second pass.
A rejected file is an incomplete check. A clean control alone cannot prove that a rule ran.
A matching example is evidence about that example. It does not cover every setting or combination of rules.

### Resolve conflicting expectations

Two reference tools can disagree on the same source.
SwiftFormat adds a trailing comma to a multiline array by default.
SwiftLint removes that comma by default.
A multiline condition can also produce competing opening brace positions.

When translating a combined policy, choose the SwiftLint result for a conflict between defaults.
Preserve explicit settings. If two explicit settings require opposite edits, choose one before applying fixes.
When measuring a reference independently, compare against that tool's own output.

### Read performance measurements

Compare the same file lists, settings and outcomes on the same host.
Include process startup in a command-line measurement.
Measure multiple sizes and separate read-only checks from edits.
Record the warmup count, sample count, median, tail latency, peak resident memory and executable size.
Check return codes and output before using a speed ratio.
A fast refusal cannot establish a performance advantage.

### Run a local benchmark

Use Swift 6 on macOS 13 or later with trusted copies of SwiftLint 0.65.1 and SwiftFormat 0.64.8.
Run the commands individually from the SwiftSift root on an idle machine.

```sh
cargo build --release --locked --offline --bin sift
swift build --package-path Examples/RuleLab -c release
lab=Examples/RuleLab/.build/release/RuleLab
"$lab" benchmark "$PWD/target/release/sift" "$(command -v swiftlint)" "$(command -v swiftformat)" > target/benchmark.json
```

The last command runs ten workloads.
To run just one, append its operation and layout before the redirection.

```sh
"$lab" benchmark "$PWD/target/release/sift" "$(command -v swiftlint)" "$(command -v swiftformat)" combined/workspace
```

### Workload register

| Operation | Sift | Reference | Expected result |
| --- | --- | --- | --- |
| lint | check | SwiftLint duplicate_imports | Clean, formatted sources remain unchanged |
| format | fix | SwiftFormat spaceAroundOperators | Each assignment gains one space on each side |
| combined | fix | SwiftFormat followed by SwiftLint | The same correction followed by a clean report |
| diagnostics | check | SwiftLint duplicate_imports with its Xcode reporter | A single warning at line 2, column 1 on standard output and status 0 |

| Layout | Files | Bindings per file |
| --- | ---: | ---: |
| single | 1 | 16 |
| workspace | 64 files across nested package and target paths with spaces and accents | 32 |
| dense | 8 files in a source folder | 1000 |

The diagnostics case uses only the single layout.
The workspace case passes a list of files. It does not build the projects.
The timings cover these specific tasks. They cannot establish the speed of a full policy or a whole Xcode build.

### Read the measurements

Each pair starts fresh processes and alternates which side runs first.
The tools use separate temporary homes for the session. Reference result caches are disabled.
The measurement excludes writing input files and reading results.
It includes process startup and any writes made by the tool.

The first two pairs are warmups. The next eleven supply the statistics and raw samples.
Each row records its file count, binding count and starting byte count.
Wall times use nanoseconds. CPU times use microseconds. Memory and executable sizes use bytes.
The summary gives medians and nearest-rank 95th percentiles. With eleven trials the latter is the slowest observation.
For a serial pipeline, add elapsed times and CPU costs and use the larger peak resident size.
The executable byte count includes all architectures in the selected file and excludes shared libraries.

The referenceOverSift value divides the reference median wall time by the Sift median.
A value above one means Sift took less time.
A difference in status, streams or bytes on any trial prevents a ratio for that row.
The difference records use zero-based trial numbers that include warmups.

Status 0 means the selected comparisons matched. Status 1 means some differed.
The current Sift warning differs from the reference, so the full matrix returns 1.
Status 2 means the comparison failed to complete. Discard any partial output.

# RuleLab

[RuleLab](../../Examples/README.md) is a standalone Swift package for measuring compatibility.
It has no dependency on the Rust CLI or on either reference binary.

1. The executable loads two package resources. Catalog decodes the examples and compares every inventory row, including the alias and options.
2. Catalog checks the pinned counts. It rejects duplicate keys, inconsistent capabilities and invalid observations.
3. Request selects a case by family and identifier. It emits data or reads one candidate from a supplied function.
4. The executable writes the result and returns a distinct status for a mismatch or an error.

The comparator sorts JSON object keys. It preserves array order, nulls, spelling and exact source bytes.
A control can differ from a lint correction. The smoke check verifies the bundled inventory. Unit tests inject input bytes and generated inventories.
They vary settings, aliases, diagnostic fields, array order, clean controls and size limits.

## Process audits

The executable supplies LocalRunner to the Catalog interface Running.
Catalog owns tool selection, fixture order, expected values and the comparison.
LocalRunner creates a private directory for each command.
Measurement is a local C target for POSIX process operations and resource accounting.
These example targets do not link to the Rust product.

1. Verify the tool versions and measure the executable files. Require trusted absolute paths. The reference audit checks both tools even for a single selected case.
2. Prepare one input. Use the fixture name for the trigger and Test.swift for the control.
3. Check an untouched copy. Verify the status, both output streams and source bytes. Accept only the supplied or canonical path on each diagnostic. Remove that field and compare the complete ordered records.
4. Fix a fresh copy of the original source. Check the status, streams and exact bytes. Repeat on the actual result in another fresh directory.
5. Emit a JSON report after all cases complete. A missing file, interrupted command or invalid request fails the audit. A report with any differences returns 1.

SwiftLint receives an isolated selection and a JSON configuration in YAML syntax.
Analyzer rules receive a single-file compilation database and the selected SDK.
SwiftFormat receives an empty configuration, the exact rule spelling and the recorded options.
Only the reference formatter audit requests deterministic Swift hashing.
The Sift audit takes a reference key and passes the native name to both commands.
A lint analyzer uses the analyze family. Other rules keep their original family.
For example, lint/trailing_newline selects lint/trailingNewline.
Keep the file marker after all options. Only the check requests JSON.
Both fixes use the same rule, including the pass over the first correction.

The reference formatter uses Swift 6.0 as its baseline.
The comparison measures native behavior on that source. It does not assert that Sift has a language version switch.

An analyzer or an item with extra settings receives an untestedSettings difference on both native sources.
The audit still records each observation. A coincidental match cannot count as a matching pair.

Sift returns 2 for an unsupported rule name. SwiftLint returns 2 for an error-level finding.
RuleLab accepts status 2 as a lint error only on a trigger that expects that status.
It checks the ordered diagnostic records and each input path.
The source must be unchanged and the error stream must be empty.
A control or warning with status 2 remains a failed check.
Both fix attempts are checked separately.

Tests exercise the same native name in two families, analyzer names, aliases, extra options and generated file paths.
They interleave checks and fixes and verify both source revisions, command arguments and report fields.

Measurement starts a separate process group without a shell and drains both streams while waiting.
Each command has a 30 second deadline and a two second cleanup budget.
Each stream and each source is limited to one MiB.
A failed capture requests termination of the group and attempts a bounded wait for the child even when the signal fails.
The command inherits tool discovery variables. Its home and temporary directories are disposable.
Only run trusted tools. The working directory provides no security sandbox.

Each cost contains monotonic wall time in nanoseconds, CPU time in microseconds and peak resident bytes from wait4.
Each binary size covers the file on disk, including all architectures.
A single observation does not establish comparative speed.

The suite uses a recording double for complete calls and injected actions for directory cleanup.
It tests control findings, missing triggers, every comparison step, status conflicts, byte bounds, settings and diagnostic paths.
Measurement tests cover cleanup, time and buffer boundaries without starting processes.
Run the external checks separately from the suite.

## Repeated comparisons

Benchmark selects the workload matrix and uses BenchmarkHosting to obtain a session.
Workspace manages cleanup for the process directories and the session.
LocalRunner gives each executable a distinct temporary home for the whole session.
This preserves warmup effects without using a developer's home.
Each command receives a new directory and private source files.

1. Resolve the three executable identities. Prepare a workload once and use the same source bytes for each side.
2. Alternate the starting side on each pair of trials. Discard the costs of the first two pairs and keep their correctness results.
3. Check the exit code, both streams and all file bytes on every invocation. The combined workload passes the actual formatter output to the linter. Add the two durations and CPU costs. Keep the larger process peak.
4. Report eleven measured samples per side. Sort wall and CPU observations independently for the median and nearest-rank 95th percentile. Keep the largest peak. Omit the ratio if any command in the workload differed.

Missing files, invalid measurements, overflow and process failures abort the report.
A completed comparison with any difference returns 1.
The suite verifies trial ordering, aggregate calculations, resource bounds, invalid inputs and teardown through a recording host.
Individual workload tests check each executable, its options and the reported tool identities.
The full matrix test checks the byte counts, invocation counts and ratio decisions together.

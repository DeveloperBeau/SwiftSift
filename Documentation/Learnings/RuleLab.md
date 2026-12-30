# RuleLab

## Clean examples and corrections

- Trap. A clean alternative can change behavior beyond the requested correction.
- Evidence. Removing a repeated import retains its attribute. The clean control uses three different imports.
- Rule. Capture the correction directly. Compare it separately from the control and repeat the fix.

## Rule selection

- Trap. A clean report can mean the target rule never ran.
- Evidence. An isolated custom rule returned an empty array with a command line rule filter. An explicit selection in the configuration found the expected token.
- Rule. Require a triggering example and a clean control. Check the reported identifier, location, message and status.

## Rule identifiers

- Trap. A deprecated spelling can produce a diagnostic under another name.
- Evidence. The sortedImports case reports sortImports.
- Rule. Keep the invocation key and reported identifier as separate fields.

## Native rule selection

- Trap. A default command can pass a clean file without running the requested check.
- Evidence. The same default command ran for both a lint error and a missing final line break. The selected commands require different names and report streams.
- Rule. Pass the qualified name to each check and both fixes. Compare the actual output with the independent reference entry.

## Settings without a native option

- Trap. A matching example can hide a setting that the command never received.
- Evidence. The recording test supplies a matching correction without forwarding the header option. Both input and control would pass on bytes alone.
- Rule. Report untested settings on both sources until the invocation applies them. Treat a missing analyzer context the same way.

## Stable diagnostic locations

- Trap. The same correction can produce different line numbers between processes.
- Evidence. In 32 SwiftFormat runs, blankLinesAfterGuardStatements reported either line 2 or lines 1 and 3. With deterministic Swift hashing all 32 reported lines 1 and 3.
- Rule. Set deterministic hashing only for the isolated SwiftFormat audit. Keep the original fixture and compare every diagnostic.

## Incorrect success

- Trap. An unavailable check and an error finding can share an exit code.
- Evidence. SwiftLint returns 2 for a force cast. Sift returns 2 for an unsupported rule name. The exit code alone cannot separate them.
- Rule. Count a native status of 2 as a reported lint error only with matching findings, an unchanged source and an empty error stream. Check each fix separately.

## Temporary paths

- Trap. The two tools can use different names for the temporary directory on macOS.
- Evidence. SwiftLint resolved the directory link and SwiftFormat reported its shorter spelling.
- Rule. Capture both paths before invoking a tool. Compare each file field against those exact byte sequences.

## Exited processes

- Trap. An unsuccessful signal can hide the original capture failure and skip cleanup.
- Evidence. An overflow followed by a fast exit produced 143 permission errors and unreaped children in 300 calls on macOS.
- Rule. Keep the capture failure. Attempt a bounded wait after every signal result.

## Warmup isolation

- Trap. A fresh home for every command discards compiler state even when the tool's result cache is off.
- Evidence. With the same source and options, SwiftLint took a median of 92 ms with a new home and 46 ms with a stable private home.
- Rule. Preserve one private home per executable across the benchmark. Refresh the files and working directory for every invocation.

## Comparing different work

- Trap. A command can return quickly because it skipped an operation or used different diagnostic rules.
- Evidence. The duplicate import comparison produced a different column, message, stream and status despite identical source bytes.
- Rule. Validate warmups and measured samples. Suppress the ratio for the entire workload on any difference.

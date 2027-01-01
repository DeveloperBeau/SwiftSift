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

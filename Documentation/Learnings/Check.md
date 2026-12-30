# Check

## Read-only checks

- Trap. Applying a proposal during a check can change a file before its diagnostics reach the caller.
- Evidence. The flow test expects an unspaced assignment and a separate three-byte replacement. The job has no writer.
- Rule. Keep the captured bytes and their proposals together until the caller finishes reporting.

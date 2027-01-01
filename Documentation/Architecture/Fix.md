# Fix

FixJob uses [Domain](Domain.md) interfaces and the Revision value from [Entities](Entities.md). The caller supplies one reader, reviser and writer. Each call operates on one explicit path.

1. Read once. Pass the complete source through the reviser. Reject a failed revision or a diagnostic outside the verified output.
2. The prepare method returns the verified RevisedSource without publishing it. The run method also asks that value to publish once. Unchanged text skips the writer.
3. On success, run returns the verified bytes and remaining findings. A read, revision or write error returns no report. The job does not retry.

A job retains its collaborators across calls and keeps no source state. Behavior tests inject errors at each stage. Flow tests interleave unmodified files and corrections, check exact path and byte transfer, and confirm a second run performs no write.

The command can transfer a prepared change to a group instead.
The preparation test checks the exact original and revised bytes, the path and the remaining diagnostic.
A writer set to fail has no effect on preparation. Read, revision and range errors still fail it.

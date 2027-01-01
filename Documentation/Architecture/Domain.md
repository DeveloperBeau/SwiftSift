# Domain

Domain defines four source contracts and two ways to inspect a captured file. It depends only on [Entities](Entities.md). It has no file system implementation.

1. CheckedSource reads one explicit path through SourceReading. It passes the exact source to Checking. An error at either step stops the operation.
2. It validates every finding and edit against the captured UTF-8 buffer. A range check cannot detect a different revision with the same boundaries. The checker must use the supplied bytes.
3. A caller can inspect the source and analysis. The caller must verify a proposed replacement before calling writeChanges. Range validity alone does not prove a change safe.
4. A write consumes the checked value. Identical bytes skip SourceWriting. A change passes the captured path, original contents and replacement to the writer once. The writer must refuse a stale revision. An error returns without a retry.

Domain/tests/Behavior.rs checks read errors, incomplete checks, invalid ranges and generated insertion points. Domain/tests/Flow.rs verifies exact bytes, error propagation and the order of calls with in-memory doubles.

## Verified revisions

RevisedSource reads one path and sends the original text to Revising. The reviser owns edit safety and stability. RevisedSource validates every remaining finding against the returned text. Its write consumes the captured original and returns the verified revision only if publication succeeds or the bytes are unchanged.

CheckedSource and RevisedSource share CapturedSource for the path, original bytes and single write decision. Both check the same UTF-8 range invariant in their respective coordinate systems. The tests cover a later diagnostic after a length change, a split Unicode scalar and failure before and after verification.

## Separate files

SourceReading and SourceWriting each offer an operation that excludes one protected path.
An adapter must verify separate files or return an error. The default methods fail without calling the ordinary methods.
The original read and replace operations remain independent.
Flow tests alternate protected requests and plain reads and writes through both interfaces.

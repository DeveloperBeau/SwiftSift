# Domain

Domain defines three source contracts and the CheckedSource value. It depends only on [Entities](Entities.md). It has no file system implementation.

1. CheckedSource reads one explicit path through SourceReading. It passes the exact source to Checking. An error at either step stops the operation.
2. It validates every finding and edit against the captured UTF-8 buffer. A range check cannot detect a different revision with the same boundaries. The checker must use the supplied bytes.
3. A caller can inspect the source and analysis. The caller must verify a proposed replacement before calling writeChanges. Range validity alone does not prove a change safe.
4. A write consumes the checked value. Identical bytes skip SourceWriting. A change passes the captured path, original contents and replacement to the writer once. The writer must refuse a stale revision. An error returns without a retry.

Domain/tests/Behavior.rs checks read errors, incomplete checks, invalid ranges and generated insertion points. Domain/tests/Flow.rs verifies exact bytes, error propagation and the order of calls with in-memory doubles.

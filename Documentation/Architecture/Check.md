# Check

CheckJob accepts a source reader and a checker through the [Domain](Domain.md) interfaces. It has no writer. Each call passes one explicit path to CheckedSource. The reader supplies the complete text. The checker receives those exact bytes. Both the original source and the proposed changes remain available to the caller.

An error stops the job without retry. A finding or edit outside the original UTF-8 boundaries is an error. Reports stay in original coordinates. A clean check retains the original text and empty lists. State belongs to one call.

Behavior tests check repeated reads of one path, failure order and every pair of offsets through byte five for a two-byte scalar. Flow tests interleave a file with a proposed change, a failure and a clean result. They verify path, bytes, call order, findings and edits with doubles.

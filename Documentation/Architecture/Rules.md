# Rules

Rules checks statements from one complete parse. The only dependency is [Entities](Entities.md). The caller supplies the exact source buffer that produced the statements. The module returns ordered findings and proposed edits. It never writes changes.

1. Read each statement once. Reject out-of-order, overlapping or invalid ranges. Never return partial results on an error.
2. Check each binding separator against the current source. Clear the import set on a binding or conditional boundary.
3. Record exact module names in a set for the current block. Report each occurrence after the first. Comments and blank lines alone leave the block open.

## Rule register

| Rule ID | Trigger | Finding range | Proposed change |
| --- | --- | --- | --- |
| `assignmentSpacing` | A simple binding with a separator other than one ASCII space on each side of the assignment sign | The entire separator | Replace it with ` = ` |
| `duplicateImports` | A repeated plain import in one unconditional block | The repeated module name | None |

Names are compared by their original UTF-8 bytes. Matching is case-sensitive. The caller must retain the original source because offsets alone cannot prove ownership. Unsupported constructs stay outside the statement stream.

The import set borrows names and holds at most the number of distinct names in a block. No state survives an analysis. Behavior tests check exact ranges, stale separators and false positives. Flow tests cover order across rules, byte preservation, mixed gaps and generated blocks.

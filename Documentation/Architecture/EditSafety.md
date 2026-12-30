# Edit safety

EditSafety depends only on [Entities](Entities.md). A caller supplies an Inspecting implementation to EditPlanner. Each inspection must return all tokens, statements, findings and edits for exactly the requested source. The inspector owns Swift syntax and rule decisions. The planner checks their consistency and never touches a file.

1. Inspect the original source. Require contiguous token coverage, ordered declaration ranges and ordered, nonempty diagnostic ranges. Require a complete separator with no adjacent whitespace. Match each remaining warning to an import. Match every noncanonical binding separator to its finding and replacement.
2. If there are no edits, return the original bytes and findings immediately. Otherwise reject overlapping, empty or out-of-order ranges. Require the registered rule ID and complete replacement. Every changed separator must contain an assignment token.
3. Copy the untouched byte runs and insert the approved replacements in source order.
4. Inspect the candidate once. Stop on an error or a pending edit. Compare the token kinds and exact text outside whitespace, including comments. Check statement roles, module names and untouched runs of bytes. Require each import warning to retain its rule ID, message and declaration position. Return the candidate and its updated findings.

The planner does not infer syntax from text. It trusts the scanner and parser for token classifications and statement ownership. The second inspection checks the proposed text with the same implementation. A disagreement returns no candidate. Both inputs stay in memory until verification finishes.

Behavior tests inject invalid ranges, missing diagnostics, unauthorized changes and unstable results. Generated cases interleave 96 combinations of spaces and tabs with clean inputs. Flow tests capture every inspector input and check the final source and diagnostic coordinates independently.

Verification tests compare independent revisions directly. They check a changed trailing space and different import ranges with identical gaps. The normal edit path copies the trailing bytes verbatim. Each comparison has its own negative case.

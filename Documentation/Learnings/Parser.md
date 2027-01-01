# Parser

## Consistent assignment spacing

- Trap. A gap on one side can resemble a safe formatting issue.
- Evidence. Swift reports inconsistent whitespace in `let x= 1` and `let x =1`. The parser accepts both `let x=1` and `let x = 1`.
- Rule. Reject one-sided gaps. Preserve the entire separator range for accepted forms.

## Inactive branches

- Trap. A successful syntax tree can hide a branch ordering error.
- Evidence. SwiftParser builds a tree for an elseif after an else. The Swift compiler rejects it. The branch tests also show how a missing terminator could expose earlier declarations.
- Rule. Track each open conditional independently. Validate all branches and expose no declarations inside them.

## Byte coordinates

- Trap. A range can point to a different source or leave an unchecked gap.
- Evidence. A byte inside an accented letter can be a valid boundary in an ASCII buffer. The range tests also reject missing and repeated bytes.
- Rule. Use one source for scanning and parsing. Check every range and require full coverage before using any statement.

## Contextual operators

- Trap. A generic closing bracket can merge with a following assignment sign in the scanner.
- Evidence. Swift accepts `let a: Array<Int>=[1]`. The scanner groups the closing angle and assignment sign into a single operator.
- Rule. Decline typed bindings and complex expressions. Never search an operator for a possible assignment.

## Script headers

- Trap. SwiftParser and the compiler can disagree on the first token.
- Evidence. Apple Swift 6.4.4 accepts a script header after an initial byte order mark. The standalone parser diagnoses a malformed macro there.
- Rule. The scanner preserves the whole header. Decline edits for that combination until both references agree.

## Nesting budgets

- Trap. An iterative scanner can accept more nesting than the Swift compiler allows.
- Evidence. Apple Swift 6.4.4 accepts a binding inside 255 nested conditions. It rejects that binding at depth 256 even when SwiftParser returns a tree without errors.
- Rule. Reserve one level for a declaration. Decline a 256th open condition even if its body is empty.

## Open directives

- Trap. The end of a file can be far from the condition that is still open.
- Evidence. With two open conditions the error belongs to the second opening. Closing that region moves the error back to the first.
- Rule. Save the start of each directive beside its branch state. Report the last entry still on the stack.

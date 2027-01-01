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

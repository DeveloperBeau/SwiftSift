# RuleLab

[RuleLab](../../Examples/README.md) is a standalone Swift package for measuring compatibility.
It has no dependency on the Rust CLI or on either reference binary.

1. The executable loads two package resources. Catalog decodes the examples and compares every inventory row, including the alias and options.
2. Catalog checks the pinned counts. It rejects duplicate keys, inconsistent capabilities and invalid observations.
3. Request selects a case by family and identifier. It emits data or reads one candidate from a supplied function.
4. The executable writes the result and returns a distinct status for a mismatch or an error.

The comparator sorts JSON object keys. It preserves array order, nulls, spelling and exact source bytes.
A control can differ from a lint correction. The smoke check verifies the bundled inventory. Unit tests inject input bytes and generated inventories.
They vary settings, aliases, diagnostic fields, array order, clean controls and size limits.

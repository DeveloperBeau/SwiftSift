# Release criteria

## v0.1 — Prove edits are safe

Ship a small Rust CLI with explicit file paths and two rules. Start with spaces around a single assignment in a simple binding such as `let count=1`. Report duplicate plain imports in the same unconditional import block without deleting them. Leave all other syntax alone. Document the supported subset and report files that cannot be checked safely.

| Input or operation | Required result |
| --- | --- |
| Run `sift check` on `let count=1` | Identify the spacing change and leave the file byte-identical |
| Run `sift fix` on the same file | Produce `let count = 1` and preserve the original line ending |
| Run fix again | Produce zero edits and skip the write |
| Repeat an import | Report the second occurrence and preserve both imports |
| Import the same module in separate conditional branches | No duplicate finding across branches |
| Assignment-like text in comments or strings, equality operators, custom operators | No edits to those spans |
| Malformed or ambiguous input, conflicting edits, unstable second pass | Report the problem and leave the file untouched |
| Failed write or concurrent source change detected before replacement | Preserve the existing file and report failure |

Exercise these cases with temporary files and golden byte comparisons, including Unicode, CRLF and missing final newlines. Reparse proposed edits and verify that the only token differences are permitted whitespace. Test valid fixtures with the Swift compiler before and after fixing. Run on disposable copies of real projects and inspect every diff before tagging v0.1. No automatic hooks or build changes.

## v1.0 — Full behavioral and feature parity

The initial baselines are [SwiftLint 0.65.1](https://github.com/realm/SwiftLint/releases/tag/0.65.1) and [SwiftFormat 0.64.8](https://github.com/swiftformat/SwiftFormat/releases/tag/0.64.8). Refresh both against the latest stable releases at the v1 release candidate, review every difference and publish the exact versions tested.

The [inventory](rules.csv) records 256 SwiftLint entries from `swiftlint rules` in an unconfigured directory and 169 SwiftFormat entries from `swiftformat --rules`, including eight deprecated names. Entries are counted per tool even when behavior overlaps. Blank columns mean the upstream listing does not supply that field. Regenerate from pinned binaries in a clean directory and compare by tool and identifier whenever baselines change.

### Compatibility modes

Provide separate SwiftLint and SwiftFormat modes. Each must reproduce its reference tool independently, including defaults, ordering, opt-ins, deprecated behavior and edge cases. Compare exact fixed bytes, diagnostics, locations, severity, reports and exit status on identical inputs. Normalize only environment-specific paths and timing. Include cases where the two tools intentionally disagree.

In unified mode, give each overlapping decision one owner. For incompatible explicit settings, identify both settings and require a resolution before writing. A single output cannot match two different reference outputs. Test unified mode separately for deterministic results and a clean second fix pass.

### Required beyond the rule list

- Support upstream configuration files, nesting, inheritance, exclusions, overrides, baselines, inline directives, custom rules and extension mechanisms. Test existing project configurations without manual translation.
- Cover all correction options, analyzer rules, compiler arguments, build logs and cross-file behavior. Twelve SwiftLint entries use SourceKit, including five analyzer rules. Use the Swift toolchain’s SourceKit for these rules and disclose toolchain prerequisites. Missing prerequisites must never yield a passing check.
- Inventory and test every upstream command, flag, option, reporter, stdin and file-list workflow, cache behavior, configuration inference and version selection. Include invalid inputs and failure paths.
- Validate equivalent editor, library, package, build, hook and CI workflows, including Xcode extensions, targets and workspaces. Follow the [integration plan](design.md).

### Release gate

For every rule, link positive, negative and configuration fixtures plus correction fixtures where applicable. Compare both isolated rules and full configurations on real projects. Track non-rule capabilities with the same evidence. Run reference binaries in development and CI only. Ship v1 only when every entry and workflow has passing evidence, with no skipped requirements or unexplained differences. Earlier milestones remain 0.x.

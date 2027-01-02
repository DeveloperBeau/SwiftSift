# Architecture

- [Entities](Entities.md) is current. It covers source offsets, token coverage, qualified names, rule identities, lint severities and check results.
- [Domain](Domain.md) is current. It covers source reading, separate files, analysis and deferred publication.
- [Lexer](Lexer.md) is current. It covers Swift names, detached combining marks, numbers, quoted text, final raw continuations, interpolation, operator arguments, bare and hash-delimited regex literals, error offsets and source preservation.
- [Parser](Parser.md) is current. It covers top-level declarations and conditional positions.
- [Preferences](Preferences.md) is current. It covers native rule lists, severity settings and conflict preferences.
- [Rules](Rules.md) is current. It includes the rule register, file boundaries, keyword checks, call arguments, conditional values in lists, module selectors, parameter labels, labelled closures, accessor prefixes, nested casts, declaration targets, multiline type arguments, pack elements, contextual prefixes, implicit members, observers, function signatures, cast types, attribute suffixes, key path arguments, condition separators, nested postfix branches, closure operands, switch subjects and separators, nested conditionals, catch clauses, argument recovery and finding ranges.
- [EditSafety](EditSafety.md) is current. It covers assignment and file boundary verification.
- [LocalFiles](LocalFiles.md) is current. It covers guarded reads, protected paths, grouped writes and replacement limits.
- [Check](Check.md) is current. It covers read-only checks.
- [Fix](Fix.md) is current. It covers verified revisions and immediate publication.
- [CLI](CLI.md) is current. It covers the sift command, selected checks, call reports, profile severities, JSON output, final newline reports, workspace fixes and editor coordinates.
- [Policy](Policy.md) is current. It covers Rust checks, documentation links and registers.
- [RustSyntax](RustSyntax.md) is current. It covers the local Rust syntax visitor.
- [RuleLab](RuleLab.md) is current. It covers the Swift fixture catalog, native selections, lint errors, process audits, benchmarks and comparator.
- [Profiles](Profiles.md) is current. It covers the standalone Swift projects and native configuration examples.

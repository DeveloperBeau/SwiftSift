# Learnings

- [Entities](Entities.md) records UTF-8 boundaries, error offsets, qualified names, rule identities and severity.
- [Domain](Domain.md) covers source revisions, deferred writes and file separation.
- [Lexer](Lexer.md) records interpolation, multiline layout, operator arguments, regex delimiters, names, numeric literals, detached combining marks, Unicode and error offsets.
- [Parser](Parser.md) covers assignment gaps, conditional order, open directives and complete source ranges.
- [Preferences](Preferences.md) records inherited rules, explicit rules and severity settings.
- [Rules](Rules.md) records assignment, import, keyword and line ending boundaries. It covers attached slashes, cast types, attribute suffixes, key path arguments, switch subjects and separators, nested conditionals, catch clauses, operators and arguments.
- [EditSafety](EditSafety.md) records stale findings, token changes and unsafe edits.
- [LocalFiles](LocalFiles.md) records stale sources, protected paths, synchronization, worker failures and safe cleanup.
- [Check](Check.md) records source and proposal separation.
- [Fix](Fix.md) records preparation and publication failures.
- [CLI](CLI.md) covers Swift byte columns, UTF-16 positions, final newline reports, batch outcomes, profile identity, configured severities, source revisions, workspace ordering and JSON output.
- [Policy](Policy.md) records dependency, casing and documentation checks.
- [RustSyntax](RustSyntax.md) covers the local Rust syntax visitor.
- [RuleLab](RuleLab.md) records corrections, rule names, unapplied settings, error status, process audits and benchmark isolation.
- [Profiles](Profiles.md) covers settings, default selections and path selection.

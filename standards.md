# SwiftSift standards

Read this file in full before contributing, briefing or reviewing. Read the relevant pages in Documentation/Architecture and Documentation/Learnings. Require the same of every agent. If code and a rule disagree, identify which is defective. Tests define observable behavior for future changes.

## Boundaries

| Ring | Responsibility | Allowed project dependencies |
| --- | --- | --- |
| Entities | Plain values and intrinsic invariants | None |
| Domain | Product decisions and capability interfaces | Entities |
| Infrastructure | One outside concern per module | Entities and the interfaces implemented |
| Shared components | Reusable presentation without feature knowledge | Entities |
| Features | One job and its state per module | Entities, domain interfaces and shared components |
| Composition | Construct and connect collaborators | All inner rings |

The command line needs no visual layer. Add shared components only for actual reuse. Put a shared decision in the innermost reachable owner. Remove duplicate decisions even if copies agree. Test product decisions without a host. Keep presentation decisions at the boundary.

Every module declares each direct dependency and builds and tests alone. Register each new module, interface edge and exception with its change. Deny unregistered modules. Tighten the policy checks each time the graph grows. The policy tool is separate from the product graph. Its only permitted dependency is the local RustSyntax crate. Neither tool may depend on product crates. Product crates may not depend on either tool.

Construct concrete collaborators only at composition. Pass required collaborators to constructors without defaults. A job receives dependencies through its own state. No implicit context or hidden globals. Record the reason for any exception at its declaration and in the register. Put files, clocks, randomness, network, SDKs, storage, secrets and OS services behind interfaces. Tests use doubles. Keep external compatibility audits separate from the suite.

Use the Rust standard library alone for the initial release. Official Apple and Swiftlang libraries are permitted when needed. Approved external Rust crates are tokio, serde, toml and clap. Keep toml and clap behind adapters for replacement after v1. Review transitive, build and test dependencies before changes. Obtain owner approval for any unapproved dependency. Implement other capabilities locally.

## Public API and layout

Read each call as a sentence. Prefer clarity over brevity. Name roles, omit redundant type words and keep one term per concept. Avoid unfamiliar abbreviations. Expose only declarations required by another module. Give each public declaration one sentence of documentation. Use a noun phrase for a thing and a verb phrase for an action.

Use imperatives for effects and noun phrases for queries. Pair mutating and returning names such as sort and sorted. Name booleans as assertions such as isEmpty. Name capabilities with a capability word such as Reading or Readable. Use nouns for identities. Name arguments by role without repeating the operation. Default only near-universal values, never collaborators.

Use UpperCamelCase for types, traits and type-like constants. Use lowerCamelCase for functions, variables, parameters, fields and variants. Keep acronyms together as in URL, userID and htmlBody. Do not use underscores, screaming case, interface prefixes or Impl suffixes. Put one public type in a file named for it. Preserve public names until a separately approved rename.

Use rustfmt with the checked settings. Use four spaces, width 100, sorted imports and stable default brace placement. Keep compiler checks enabled except for the documented casing overrides. Check names beyond the automated subset during review.

### Exception register

| Form | Reason |
| --- | --- |
| Cargo.toml, Cargo.lock, main.rs, lib.rs and mod.rs | Cargo and Rust entry conventions |
| Rust keywords, standard library paths and required trait methods | Compiler or upstream API spelling |
| Fixed serialized fields, command flags and upstream rule identifiers | Preserve external compatibility |
| Positional Rust calls and explicit constructors | Rust has no Swift argument labels or default parameters |
| non_snake_case, non_upper_case_globals and non_camel_case_types lint overrides | Rust conventions conflict with project casing |
| SameLineWhere braces | Stable rustfmt supplies this default without a nightly setting |
| Measurement.h and POSIX identifiers | The SwiftPM C target uses its module name for the umbrella header. System calls, fields and flags retain their supplied names. |

## Verification

Run steps 1 through 4 from the root workspace and independently in Tools/RustSyntax and Tools/Policy. Run step 5 only in Tools/Policy.

1. `cargo fmt --check`
2. `cargo clippy --locked --offline --all-targets -- -D warnings`
3. `cargo build --locked --offline --all-targets`
4. `cargo test --locked --offline`
5. `cargo run --locked --offline`

For the Swift example, run `swift test --package-path Examples/RuleLab` and `swift run --package-path Examples/RuleLab RuleLab verify`. Its SwiftPM targets are independent of the Rust workspace. Keep the reference tools outside the suite.

Run `swift test --package-path Examples/NAME` for each package in the [profile register](Examples/README.md). Replace NAME with the package folder.

Run `mkdir -p target` first. Build the user guide with `xcrun docc convert Documentation/SwiftSift.docc --output-dir target/SwiftSift.doccarchive --warnings-as-errors --analyze` on macOS. Keep the archive under target.

Build every target and run the full suite before each commit and after each merge. Every module owns tests. Coverage is a floor. Test every feature, seam and full flow with success, failure, misuse and bounded fuzz cases. Test false positives and false negatives. Cross each boundary with independent hand-written expected values at the receiving end. Interleave positive and negative cases. Exercise races, teardown, exactly-once behavior and memory bounds where relevant. Name tests for their proof. Bound waits and name stalled operations. Diagnose flakes without retries or skips.

Before mutation, require two independent owner-designated reviewers to inspect the same production code, tests and expected mutation table. Both must find no faults and declare it shippable. Fix findings and repeat both reviews after any change. Missing approval blocks mutation.

Break one rule at a time in a disposable copy outside the repository. Predict the named assertion failure first. A build failure, timeout or unrelated failure proves nothing. Restore exact bytes and verify the suite. Record the verdict externally. Never store mutations here or replay them across branches. Use the committed tests for future work.

## Documentation

Describe only working behavior. Use short plain sentences and one topic per paragraph. Avoid semicolons. Number ordered steps and use bullets for unordered items. Comments explain what or why. Keep decisions and planning outside the repository. Use relative paths. Omit personal names, machine names and local paths. Update both documentation indexes and relevant register rows with each change. Record a trap, its evidence and the resulting rule for each learning.

## Pull requests

Use separate worktrees and branches. Never commit to release or develop. Standalone PRs target release, the default branch. Reserve develop for a series. Branch each change from the latest change in the series and target develop with each PR. Merge in order. After a release merge, synchronize release into develop through a PR. Build and test before the next series PR. Integrate release before mutation, never after. Stop if synchronization or approval is missing.

Only the owner opens and merges PRs. Both branches require PRs and forbid deletion and force pushes. The current sole-collaborator policy requires zero GitHub approvals. Never self-approve. Never bypass or change protections. The owner decides when to merge develop into release and whether to retire or recut develop. Keep history intact.

Use plain engineering language for hosted changes. Omit internal process details, assistants, co-author trailers and em dashes. Check every message. Keep work local unless the owner explicitly authorizes publication.

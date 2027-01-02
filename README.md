# SwiftSift

Check Swift code and fix assignment spacing or line endings with a single Rust executable.
Sift runs locally without a separate linter or formatter.

**Current scope**

Without `--rule`, the CLI checks simple bindings and repeated plain imports.
It rejects unsupported declarations. Use `sift rules` to inspect native profiles.
The `--rule` option runs one of 14 checks. Four can change file boundaries or line endings.
The other ten report forced casts, forced tries, fallthrough, legacy calls, missing messages, false assertions and localization issues.
These checks leave the source unchanged.
Pass `--config` with one lint check to apply its [native severity setting](Documentation/SwiftSift.docc/Profiles.md).
The remaining selections are unavailable as individual checks.
See the [rule register](Documentation/Architecture/Rules.md) and [parser boundaries](Documentation/Architecture/Parser.md).

[Installation](Documentation/Installation.md) · [Swift-DocC guide](Documentation/SwiftSift.docc/SwiftSift.md) · [Example projects](Examples/README.md)

## Try it

From the repository root on macOS with stable Rust installed, run the following commands one at a time.

```sh
cargo build --release --locked --offline --bin sift
printf 'let limit=1\n' > target/Example.swift
./target/release/sift check -- target/Example.swift
./target/release/sift fix -- target/Example.swift
./target/release/sift check -- target/Example.swift
```

The first check reports a warning and returns 1.
The fix changes the binding to `let limit = 1`. The final check returns 0.
A second fix skips the write. Sift reports repeated imports and leaves them in place.

To check one rule on its own, use a qualified name.

```sh
./target/release/sift check --rule lint/forceTry --reporter xcode -- target/Example.swift
./target/release/sift check --rule lint/xctfailMessage --reporter xcode -- target/Example.swift
./target/release/sift check --rule lint/trailingNewline --reporter json -- target/Example.swift
./target/release/sift fix --rule format/linebreaks -- target/Example.swift
```

To try a translated profile, run this check on a new example.

```sh
printf 'let count = value as! Int\n' > target/Cast.swift
./target/release/sift check --config Examples/Kodeco/.swiftsift.toml --rule lint/forceCast -- target/Cast.swift
```

The Kodeco setting reports a warning. Without `--config`, the same cast is an error.
The [command guide](Documentation/SwiftSift.docc/CheckAndFix.md) lists the names, safe corrections and limits.

## Choose a configuration

Copy one of the [example profiles](Examples/Configuration/README.md) to `.swiftsift.toml`.
Pass its path with `--config`. Sift only reads a profile when you supply it.

| File | Use it to |
| --- | --- |
| [Defaults.toml](Examples/Configuration/Defaults.toml) | Pin the built-in selections. Uncomment individual entries to opt in. |
| [Minimal.toml](Examples/Configuration/Minimal.toml) | Try two spaces per level, a 120-column wrapping target and two lint levels. |
| [Tabs.toml](Examples/Configuration/Tabs.toml) | Compare the same line limits with one tab per level and a tab width of four. |

```sh
cp -n Examples/Configuration/Minimal.toml .swiftsift.toml
./target/release/sift rules --config .swiftsift.toml
printf 'let count = value as! Int' > target/Profile.swift
./target/release/sift check --config .swiftsift.toml --rule lint/forceCast -- target/Profile.swift
./target/release/sift check --config .swiftsift.toml --rule lint/trailingNewline -- target/Profile.swift
```

The short examples turn a forced cast into a warning and a missing final newline into an error.
Run each check explicitly. Sift lists the style rules but does not yet enforce indentation, line length or wrapping.

## Choose when to run

| Where | How |
| --- | --- |
| [Terminal](Documentation/SwiftSift.docc/CheckAndFix.md) | Use `sift check -- File.swift` or `sift fix -- File.swift`. Supply multiple paths in one call. |
| [SwiftPM](Documentation/SwiftSift.docc/SwiftPackages.md) | Check selected sources before `swift build` or `swift test`. |
| [Xcode](Documentation/SwiftSift.docc/Xcode.md) | Add an opt-in Run Script phase before or after compilation. Use a shared aggregate target for a workspace. |
| [Git and CI](Documentation/SwiftSift.docc/GitAndCI.md) | Check staged files, outgoing revisions or a clean checkout. Sift installs no hooks. |
| [RuleLab](Documentation/SwiftSift.docc/RuleLab.md) | Compare Sift with 425 reference entries, including clean controls, diagnostics and repeated edits. |
| [Benchmarks](Documentation/SwiftSift.docc/Compatibility.md) | Compare local executables on identical source sets. Inspect timing, memory and differences. |
| [Rule selections](Documentation/SwiftSift.docc/Profiles.md) | Run `sift rules` for defaults or `sift rules --config Examples/Airbnb/.swiftsift.toml` for a profile. |
| [Style examples](Examples/README.md) | Open Swift packages for Airbnb, Kodeco, Infinum and the two tools' own styles. |

With no rule option, warnings and errors go to standard error.
[Status 0](Documentation/SwiftSift.docc/Diagnostics.md) means clean, 1 means findings remain and 2 means a check failed.

With `--rule`, a lint warning returns 0 and a format difference returns 1.
A lint error returns 2. By default, forced casts and forced tries are errors.
JSON goes to standard output. Check standard error for configuration warnings and failed files.
Pass workspace files in one call. On macOS, Sift can prepare several fixes together and publishes each file in argument order.
A failed shared flush prevents publication of that group. Earlier replacements remain in place.
Review the [file replacement limits](Documentation/Architecture/LocalFiles.md) before running fixes.

## Open the documentation

```sh
mkdir -p target
xcrun docc convert Documentation/SwiftSift.docc --output-dir target/SwiftSift.doccarchive --warnings-as-errors
open target/SwiftSift.doccarchive
```

The [installation guide](Documentation/Installation.md) covers prerequisites and local setup.
The DocC archive opens in Xcode without a documentation plugin.

## Contributing

Read [the standards](standards.md), [architecture](Documentation/Architecture/README.md) and [learnings](Documentation/Learnings/README.md).
Run the gates in the standards before committing.

## License

[MIT](LICENSE). See the [example notices](Examples/NOTICES.md) for attribution.

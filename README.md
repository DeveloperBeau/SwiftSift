# SwiftSift

Check Swift code and fix assignment spacing with a single Rust executable.
Sift runs locally without a separate linter or formatter.

**Current scope**

The CLI supports simple bindings and repeated plain imports.
It rejects unsupported syntax. Use `sift rules` to inspect native profiles.
Check and fix still use the built-in checks. A listed name does not imply an implemented rule.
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

## Choose when to run

| Where | How |
| --- | --- |
| [Terminal](Documentation/SwiftSift.docc/CheckAndFix.md) | Use `sift check -- File.swift` or `sift fix -- File.swift`. Supply multiple paths in one call. |
| [SwiftPM](Documentation/SwiftSift.docc/SwiftPackages.md) | Check selected sources before `swift build` or `swift test`. |
| [Xcode](Documentation/SwiftSift.docc/Xcode.md) | Add an opt-in Run Script phase before or after compilation. Use a shared aggregate target for a workspace. |
| [Git and CI](Documentation/SwiftSift.docc/GitAndCI.md) | Check staged files, outgoing revisions or a clean checkout. Sift installs no hooks. |
| [RuleLab](Documentation/SwiftSift.docc/RuleLab.md) | Inspect triggering sources, clean controls, diagnostics and expected edits for 425 reference entries. |
| [Benchmarks](Documentation/SwiftSift.docc/Compatibility.md) | Compare local executables on identical source sets. Inspect timing, memory and differences. |
| [Rule selections](Documentation/SwiftSift.docc/Profiles.md) | Run `sift rules` for defaults or `sift rules --config Examples/Airbnb/.swiftsift.toml` for a profile. |
| [Style examples](Examples/README.md) | Open Swift packages for Airbnb, Kodeco, Infinum and the two tools' own styles. |

Warnings and errors go to standard error.
[Status 0](Documentation/SwiftSift.docc/Diagnostics.md) means clean, 1 means findings remain and 2 means a check failed.
Each file is independent. Review the [file replacement limits](Documentation/Architecture/LocalFiles.md) before running fixes.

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

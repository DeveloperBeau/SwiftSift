# Install SwiftSift

## Requirements

Use macOS and a current stable Rust toolchain with Cargo.
The examples use Swift 6 and the documentation uses Swift-DocC.
Xcode supplies both. The product binary has no Swift package dependency.

## Build from source

Run the following from a SwiftSift checkout containing the CLI package.

```sh
cargo build --release --locked --offline --bin sift
./target/release/sift --version
./target/release/sift --help
```

The build uses the committed lockfile and local crates.
The offline option prevents Cargo from contacting the package registry.

## Choose a location

- For this shell, run `export PATH="$PWD/target/release:$PATH"` at the checkout root.
- For a single project, copy the executable to a folder such as `Tools/bin` under that project's root. Keep the copy out of Git.
- For CI, build from a pinned revision and use the executable matching the host architecture.

Run `sift --version` to verify the shell path.
When using a project-local binary in Xcode, add the binary and each source path to the phase inputs.
The [Xcode guide](SwiftSift.docc/Xcode.md) shows the script and both exit policies.

## Upgrade or remove

Build the new revision and verify its version before replacing your copy.
To remove a local installation, remove only the copy you installed and any path entry or phase you added.
The command installs no plugin, hook or background process.

## Read the full guide

From the SwiftSift checkout, build the catalog and open the resulting archive.

```sh
mkdir -p target
xcrun docc convert Documentation/SwiftSift.docc --output-dir target/SwiftSift.doccarchive --warnings-as-errors
open target/SwiftSift.doccarchive
```

The [catalog source](SwiftSift.docc/SwiftSift.md) is in Git.
The generated archive stays in the ignored build folder.

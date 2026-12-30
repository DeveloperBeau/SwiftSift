# Build and install Sift

Build the command with a recent stable Rust toolchain on macOS.

## Overview

### Build one binary

1. Open the root of a SwiftSift checkout that contains the CLI package.
2. Confirm the toolchain can build the workspace.
3. Build the optimized executable and run its help command.

```sh
rustc --version
cargo --version
cargo build --release --locked --offline --bin sift
./target/release/sift --version
./target/release/sift --help
```

The current product crates are local.
The locked build preserves the existing Cargo dependency resolution.
Offline mode prevents Cargo from contacting the registry.
The Swift examples require a Swift 6 toolchain. The binary itself has no Swift package dependency.

### Use a project-local copy

The following example creates a copy under Cargo's build folder and updates the current shell.
Xcode does not read this shell change. Supply a stable path to a separate executable copy in the consuming project.

```sh
mkdir -p target/bin
install -m 755 target/release/sift target/bin/sift
export PATH="$PWD/target/bin:$PATH"
sift --version
```

Run the install command only for a destination you own.
It replaces an older binary at that path.
Use a path such as `Tools/bin/sift` in the consuming project and keep the binary out of source control.
Remove the copy to uninstall it. No service or hook is installed.

### Verify the installation

Use a new scratch file in a trusted local directory.
See <doc:CheckAndFix> for the expected output and return codes.

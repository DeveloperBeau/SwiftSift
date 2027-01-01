# Check changes with Git and CI

Choose the source revision explicitly before running the command.

## Overview

### Check the staged version

A commit uses the Git index. The file on disk may contain additional changes.
The following example checks one tracked file after staging it.
Save the example as a shell script and run it from the project root.

```sh
set -eu
scratch=$(mktemp -d)
trap 'rm -f "$scratch/Defaults.swift" && rmdir "$scratch"' EXIT
git show ':Sources/Flags/Defaults.swift' > "$scratch/Defaults.swift"
sift check -- "$scratch/Defaults.swift"
```

The diagnostic path names the temporary copy.
A missing index entry fails the command. Use this example only for a file that must exist.
An existing pre-commit hook can call the script. Review the hook before editing it.
Never format the working tree and stage it automatically. This can stage unrelated edits.

### Check a committed file before pushing

```sh
git show HEAD:Sources/Flags/Defaults.swift
```

Inspect the committed version. To check it programmatically, use the staging example with `HEAD:Sources/Flags/Defaults.swift` in place of `:Sources/Flags/Defaults.swift`.
An actual pre-push hook can receive more than one ref. Use each outgoing commit ID supplied on standard input and handle deletions separately.
The command does not install a hook or select a ref.

### Run a CI check

Use a clean checkout and a pinned binary built for the CI host.
Pass the intended paths to the check step and retain standard error in the job log.

```sh
sift --version
sift check -- Sources/Flags/Defaults.swift Tests/FlagsTests/Inputs.swift
```

A strict job fails on either status 1 or status 2.
Use the advisory example in <doc:Xcode> when only a failure to run should stop the job.

# Check a Swift package

Choose explicit source files and run a read-only check from the package root.

## Overview

### Run before the build

Suppose a target contains `Sources/Flags/Defaults.swift` with a simple Boolean binding.

```swift
let usesCache = true
```

Run these commands in the package folder.

```sh
sift check -- Sources/Flags/Defaults.swift && swift build
```

A nonzero check prevents the build. Run `swift build` separately if the check is advisory.
The CLI does not edit your package manifest or install a build plugin.

### Check multiple targets

Use a single call to check files shared by a library, test target and executable.

```sh
sift check -- Sources/Flags/Defaults.swift Tests/FlagsTests/Inputs.swift
```

Keep generated and dependency sources out of the list unless you own them.
Do not add Package.swift to the current check. Its manifest syntax is outside the parser subset.

### Open the examples

Open any example's Package.swift in Xcode.
Select the package scheme and choose Product > Test.
<doc:RuleLab> explains the catalog. <doc:Profiles> explains the five sample packages.

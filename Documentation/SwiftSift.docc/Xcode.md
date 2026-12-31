# Check Xcode targets and workspaces

Send diagnostics to the build log from an opt-in Run Script build phase.

## Overview

### Add a target check

1. Build a local copy of `sift` as described in <doc:Install>.
2. Select the target in Xcode. Open Build Phases and add a Run Script phase.
3. Use the default sh shell. Add the executable as the first input file and one Swift file as the second.
4. Choose `$(SRCROOT)` as the base for each input. Append a slash and then `Tools/bin/sift` or `Sources/Flags/Defaults.swift`.
5. Add the script below. Move the phase before Compile Sources for immediate feedback or after compilation to run later.

```sh
set -eu
"$SCRIPT_INPUT_FILE_0" check -- "$SCRIPT_INPUT_FILE_1"
```

Use an absolute path from the build environment so Xcode can locate a file with spaces.
Declare every input the phase reads. Keep script sandboxing enabled.
This phase produces diagnostics only. To run it on every build, clear Based on dependency analysis for the phase.

### Let warnings through

The strict phase above fails when a warning remains.
To allow status 1 while preserving a failure to run, use the following script instead.

```sh
set -eu
result=0
"$SCRIPT_INPUT_FILE_0" check -- "$SCRIPT_INPUT_FILE_1" || result=$?
if [ "$result" -ne 1 ]
then
    exit "$result"
fi
```

Do not suppress standard error. It carries the navigation information.
Select a warning or syntax error in the Issue navigator to open the source location.
An unsupported token points to its start. An unterminated string points to its opening delimiter.
File access failures identify the file without a line or column.
Use <doc:Diagnostics> to interpret the rule ID and UTF-8 position.

### Select a single line ending check

Use the same two inputs for a selected check. Keep both output streams in the build log.

```sh
set -eu
"$SCRIPT_INPUT_FILE_0" check --rule lint/trailingNewline --reporter xcode -- "$SCRIPT_INPUT_FILE_1"
```

A lint warning appears in the Issue navigator and allows the build to continue.
Use `format/linebreaks` to report non-LF endings as errors.
A formatter error can fail the build even if a wrapper changes the exit code.
Choose a read-only check for build phases and run the corresponding fix outside the build.

### Apply a profile to a lint check

Add the native profile as a third input file. Choose `$(SRCROOT)` as the base for `.swiftsift.toml`.
Keep the executable and source as the first and second inputs.
The following phase uses the configured level for forced tries.

```sh
set -eu
"$SCRIPT_INPUT_FILE_0" check --rule lint/forceTry --config "$SCRIPT_INPUT_FILE_2" --reporter xcode -- "$SCRIPT_INPUT_FILE_1"
```

An error fails the phase. A warning appears in the Issue navigator and allows the build to continue.
The explicit rule still runs when the profile omits it from the rule list.
See <doc:Profiles> for supported levels and the behavior of invalid settings.

### Share a check across projects

Use one aggregate target in the workspace.
Add the target to the shared scheme's Build action.
Give the phase one input for the executable and one input per selected file from both projects.
For three sources the last command becomes the following.

```sh
"$SCRIPT_INPUT_FILE_0" check -- "$SCRIPT_INPUT_FILE_1" "$SCRIPT_INPUT_FILE_2" "$SCRIPT_INPUT_FILE_3"
```

List a shared source once. Remove duplicate target phases for those same inputs.
Use target dependencies when a successful check must precede compilation.
Run fixes manually outside the build to avoid changing compiler inputs mid-build.

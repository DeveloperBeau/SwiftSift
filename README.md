# SwiftSift

SwiftSift is a Swift linting and formatting project in early development.
There is no Swift checker or formatter to install yet.

## Contributing

Read [the project standards](standards.md) first.
The [architecture index](Documentation/Architecture/README.md) describes each Rust module, including the source contracts and development tools.
The [learnings index](Documentation/Learnings/README.md) records known pitfalls.

To check the repository, run the following commands from its root with Rust and Cargo installed.

```sh
cd Tools/Policy
cargo run --offline --locked
```

The checker reports the first violation and exits with status 1.
It prints `Policy passed` on success.
Run the full verification sequence in the standards before committing.

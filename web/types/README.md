# Web types

This directory contains the TypeScript declarations shared by the embedded Web
UI, the Playground and the Rust HTTP and WebAssembly backends. The declarations
and their documentation come from the Rust types. Edit the Rust definition or
its `#[ts(...)]` attributes, then regenerate from the repository root:

```sh
just web-types
```

The recipe runs the ts-rs export tests with all features, including `web-types`.
Cargo sets the export directory in `.cargo/config.toml`. Each type has its own
module, including `serde_json/JsonValue.ts` for arbitrary JSON. The UI
re-exports the types it uses through `web/ui/src/types.ts`.

Commit the generated declarations with their Rust changes. CI regenerates into
an empty directory and compares the two trees to catch changed, obsolete and
untracked files.

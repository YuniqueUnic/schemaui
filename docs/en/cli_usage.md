# schemaui-cli Usage Guide

`schemaui-cli` is the official command-line wrapper around the `schemaui`
library. It accepts JSON Schema + config snapshots, defaults to the interactive
TUI when no mode subcommand is provided, and can expose explicit `completion`
(feature-gated), `tui`, `web`, `tui-snapshot`, and `web-snapshot` subcommands.
This guide mirrors the actual code in `schemaui-cli/src/main.rs` so the
behaviour stays predictable.

## 1. Install & Run

### From source

```bash
cargo run -p schemaui-cli -- tui --schema ./schema.json --config ./config.yaml
```

### Install as a binary

<!-- AUTO-GENERATED:CLI-INSTALL:BEGIN -->

The installed binary is always named `schemaui`, so the normal entry point is
`schemaui -c ./config.json`.

Choose one of the supported channels:

#### Cargo (`cargo install`)

Build from crates.io with Cargo.

```bash
cargo install schemaui-cli
```

#### Cargo binstall

Fetch prebuilt GitHub release binaries through cargo-binstall.

```bash
cargo binstall schemaui-cli
```

#### Homebrew

Install from the repository tap on macOS or Linux.

```bash
brew install YuniqueUnic/schemaui/schemaui
```

#### Scoop

Install on Windows from the repository-hosted Scoop manifest.

```bash
scoop install https://raw.githubusercontent.com/YuniqueUnic/schemaui/main/packaging/scoop/schemaui-cli.json
```

#### Direct download

Download the matching archive from
`https://github.com/YuniqueUnic/schemaui/releases/latest`, extract `schemaui` /
`schemaui.exe`, and place it on your `PATH`.

#### WinGet

After the community repository accepts a release, install it by package ID. For
a version still under review, enable local manifests once in an administrator
shell with `winget settings --enable LocalManifestFiles`, then use
`winget install --manifest <dir>` with its version directory from
`packaging/winget`.

```bash
winget install --id YuniqueUnic.schemaui-cli --exact --source winget
```

<!-- AUTO-GENERATED:CLI-INSTALL:END -->

```bash
schemaui --help
```

If you omit a mode subcommand, `schemaui` falls back to the TUI flow, so the
following invocations are equivalent:

```bash
schemaui --schema ./schema.json
schemaui tui --schema ./schema.json
```

### Shell completion

Builds with the `completion` feature include a `clap_complete`-backed completion
generator. To keep the default binary slimmer, this subcommand is feature-gated:

```bash
cargo install schemaui-cli --features completion
```

Then you can generate shell completions with:

```bash
schemaui completion bash > ~/.local/share/bash-completion/completions/schemaui
schemaui completion zsh > ~/.zfunc/_schemaui
schemaui completion fish > ~/.config/fish/completions/schemaui.fish
schemaui completion powershell > ~/.config/powershell/completions/_schemaui.ps1
```

Supported shells are `bash`, `zsh`, `fish`, and `powershell`.

## 2. Execution Flow

```
┌────────┐ args┌───────────────┐ schema/config ┌──────────────┐ result ┌────────────┐
│  clap  ├────▶│ InputSource   ├──────────────▶│ SchemaUI     ├──────▶│ io::output │
└────┬───┘     └─────────┬─────┘               │ (library)    │        └────┬───────┘
     │ diagnostics       │ format hint         └─────┬────────┘             │  writes
┌────▼─────────┐         │ DocumentFormat            │ validator            ▼  files/stdout
│Diagnostic    │◀────────┘ (extension or default)    │
│Collector     │                                     ▼
└──────────────┘                               Interactive UI
```

Key components:

- **`schema_source`** – resolves explicit `--schema`, config-file declarations,
  remote/local schema loading, and final fallback inference in one place.
- **`FormatHint`** – inspects extensions and ensures disabled formats are
  rejected before parsing.
- **`DiagnosticCollector`** – aggregates every input/output issue and aborts
  early if anything is wrong.
- **`completion`** – renders shell completion scripts from the same command
  graph used for runtime parsing.
- **`SchemaUI`** – same runtime used by library consumers; the CLI only wires up
  arguments.

## 3. Input Modes

| Flag                  | Behaviour                                                                      | Notes                                                                                  |
| --------------------- | ------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `-s, --schema <SPEC>` | Local path, `file://`, `http(s)://`, literal JSON/YAML/TOML, or `-` for stdin. | Explicit schema wins over any declaration found inside `--config`.                     |
| `-c, --config <SPEC>` | Same loading semantics as `--schema`.                                          | Optional; if `--schema` is omitted the CLI tries config declarations before inferring. |

Constraints enforced by code:

- `stdin` can only be consumed once, so `--schema -` and `--config -` cannot be
  combined.
- Resolution priority is: `--schema` > config declaration > inferred schema.
- Relative local declarations are resolved against the config file's directory.
  For inline/stdin config payloads, relative paths are resolved against the
  current working directory.
- HTTP(S) schema loading is controlled by the `schemaui-cli` `remote-schema`
  feature, which is enabled by default for the CLI. Local paths and `file://`
  URLs always work, and the `schemaui` library crate keeps remote schema loading
  disabled by default. The library crate defaults to `tui + json`, while the CLI
  defaults to the convenience-oriented feature set.
- `json`, `yaml`, and `toml` are all real feature gates. Keep at least one of
  them enabled; disabling all three fails the build with a clear error.

In YAML, an unquoted decimal integer above `u64::MAX` can lose precision when
read as a floating-point number. Quote it to preserve every digit as text, or
add `!!int` to reject the out-of-range value. A value with a custom tag, local
(`!widget`) or global (`!<tag:example.org,2026:item>`), is rejected, because
JSON cannot keep the tag.

### Config schema auto-detection

When only `--config` is provided, `schemaui-cli` scans the config for a schema
hint before falling back to `schema_from_data_value`.

Supported declarations:

- **JSON**: root `$schema`
- **TOML**: `#:schema https://example.com/schema.json`
- **YAML**: `# yaml-language-server: $schema=...`
- **YAML fallback**: `# @schema ...`

JSON declarations are treated as metadata, so the root `$schema` key is removed
from the in-memory defaults before validation/output.

## 4. Output & Persistence

- Repeat `-o, --output <DEST>` or list several destinations after one
  occurrence. Use `-` for stdout. Prefix a file name starting with a dash with
  `./`.
- When no destination is set, the CLI writes to stdout. Pass
  `--temp-file <PATH>` if you explicitly want a fallback file instead.
- `--no-pretty` toggles compact serialization; pretty output is the default.
- `--force`/`--yes` allows overwriting existing files. Without the flag the CLI
  refuses to run when a destination already exists.

Internally this is powered by `io::output::OutputOptions` so embedding projects
can reuse the exact same serialization logic.

### Workspace records

| Endpoint                     | `--schema` / `--config` reads                                       | `-o` writes                          |
| ---------------------------- | ------------------------------------------------------------------- | ------------------------------------ |
| `-`                          | Standard input                                                      | Standard output                      |
| File path                    | The named file                                                      | The named file                       |
| URL or inline document       | The document                                                        | —                                    |
| `record:<topic>`             | The latest schema or answer for this topic in the current workspace | This run's schema and answer         |
| `record:<workspace>/<topic>` | The same lookup in the named workspace                              | The same pair in the named workspace |

Use `schemaui web --schema form.json -o record:deploy` to save the submitted
answer and its resolved schema. To ask again with the last answer prefilled, run
`schemaui web --schema record:deploy --config record:deploy -o record:deploy`.
Add `-o export.yaml -o -` to also write a YAML file and print the same YAML to
stdout. Plain `--schema -` with no output destination reads stdin and writes
stdout.

Each topic and optional workspace is a single directory name without separators,
line breaks or surrounding whitespace. The prefix `record:` selects a record
endpoint. To use a YAML mapping beginning with that prefix, pass it through a
file or stdin.

`schemaui record-dir` prints the current workspace's absolute record directory
and creates nothing. Set `SCHEMAUI_HOME` to override the record home. An empty
value selects the platform default, and a relative path starts at the current
directory. Drafts continue using their state directory.

| Platform                    | Default record home                                                    |
| --------------------------- | ---------------------------------------------------------------------- |
| macOS                       | `~/Library/Application Support/schemaui/records`                       |
| Linux and other XDG systems | `$XDG_DATA_HOME/schemaui/records` or `~/.local/share/schemaui/records` |
| Windows                     | `%LOCALAPPDATA%\schemaui\records`                                      |

The workspace is the outermost Git repository containing the current directory
after resolving symlinks. The search stops before the user's home directory or
the filesystem root. If it selects a linked worktree, it continues from its main
repository. Outside Git, the current directory supplies the name (`root` at the
filesystem root).

Before starting the UI, the CLI announces two absolute paths per distinct record
on stderr, in this order.

```text
schemaui: record schema <ABS_PATH>
schemaui: record answer <ABS_PATH>
```

When a session submits an answer, the CLI writes the resolved schema to
`schemas/` and the answer to `answers/`. Cancellation and timeout leave both
directories untouched. **Exit without saving** submits the last value explicitly
saved in this session, or cancels when there was none. Defaults and restored
drafts do not count as explicit saves. Both names use
`<topic>-YYYYMMDD-HHMMSS.<ext>` with one local timestamp per run (UTC if the
system cannot determine its local offset). The schema keeps its detected format,
with JSON as the default. The answer follows the explicit file output format,
then the config extension, then the schema extension, then the default format
(JSON in the standard CLI). Existing records require `--force`. Reading selects
the latest timestamp for the exact topic among `.json`, `.yaml`, `.yml` and
`.toml` files. A missing topic reports the directory searched.

## 5. Argument Reference

| Flag                   | Description                                         | Code hook                           |
| ---------------------- | --------------------------------------------------- | ----------------------------------- |
| `-o, --output <DEST>`  | Append destinations (`-` writes to stdout).         | `build_output_options`              |
| `--title <TEXT>`       | Overrides the active UI header title.               | `SchemaUI::with_title`              |
| `--description <TEXT>` | Overrides the active UI header description.         | `SchemaUI::with_description`        |
| `--temp-file <PATH>`   | Write to this file when no `--output` is given.     | `build_output_options`              |
| `--no-temp-file`       | Compatibility no-op; stdout is already the default. | `build_output_options`              |
| `--no-pretty`          | Emit compact JSON/TOML/YAML.                        | `OutputOptions::with_pretty(false)` |
| `--force`, `--yes`     | Allow overwriting files.                            | `ensure_output_paths_available`     |
| `--timeout <SECONDS>`  | End the session after SECONDS and exit with code 4. | `SchemaUI::with_timeout`            |

## 6. Usage Examples

### Schema + config + dual outputs

```bash
schemaui tui \
  --schema ./schema.json \
  --config ./config.yaml \
  -o - ./edited.toml
```

### Config only (schema inferred)

```bash
cat defaults.yaml | schemaui --config - --output ./edited.json
```

### Config only with schema declaration

```bash
schemaui web --config ./config.yaml
```

```yaml
# yaml-language-server: $schema=./schema.json
name: api
port: 8080
```

### Explicit schema override beats the file header

```bash
schemaui \
  --schema https://example.com/runtime.schema.json \
  --config ./config.toml
```

### Inline schema to avoid double-stdin

```bash
schemaui tui \
  --schema '{"type":"object","properties":{"host":{"type":"string"}}}' \
  --config ./config.json -o -
```

### Generate a completion script (`completion` feature)

```bash
schemaui completion bash
```

## 7. Diagnostics & Errors

- **Aggregated reporting** – `DiagnosticCollector` stores every input/output
  issue (conflicting stdin, disabled format, existing files) and prints them as
  a numbered list before exiting with a non-zero code.
- **Format inference** – `resolve_format_hint` warns when an extension requires
  a disabled feature (e.g., `.yaml` without the `yaml` feature). The CLI stops
  immediately instead of failing later during serialization.
- **Runtime errors** – everything else bubbles through `eyre`, so stack traces
  include context like `failed to parse config as yaml` or
  `failed to compile JSON schema`.
- **Exit actions** – **Exit** in the browser or **Ctrl+Q** in the TUI validates
  and submits the current answers, including edits. **Exit without saving** in
  the browser or **Ctrl+C** in the TUI submits the last explicit save, or exits
  with **code 130** when there was none. A save counts after a successful draft
  write or, when no draft store is configured, after saving the value in memory.
  Cancellation keeps an existing draft and writes no outputs or records. The
  browser asks once when leaving unsaved edits. In the TUI, press **Ctrl+C** to
  confirm leaving. **Ctrl+Q** submits valid edits even after a leave prompt.
  Pressing it again on an invalid form confirms leaving.
- **Timeouts** – `--timeout SECONDS` ends the session once the deadline passes.
  Both the TUI and the Web UI count the remaining time down in place, so the
  deadline never arrives unannounced; the Web command also states the budget on
  stderr when it announces the URL, for whoever is watching the terminal rather
  than the browser. A timed-out session **writes no output** (a half-filled form
  is not an answer) and exits with **code 4**, which is deliberately distinct
  from the generic `1` so a wrapper script can tell "nobody answered" apart from
  "the run failed". `--timeout 0` means no deadline; the snapshot subcommands
  ignore the flag entirely.

  ```bash
  # Give the user 10 minutes, then give up without writing anything.
  schemaui web --schema ./schema.json -o ./answer.json --timeout 600
  ```

## 8. Library Interop

The CLI is a thin wrapper over `SchemaUI`:

```rust
let mut ui = if let Some(defaults) = config_value {
    SchemaUI::new(defaults).with_schema(schema)
} else {
    SchemaUI::from_schema(schema)
};
if let Some(title) = cli.title.as_ref() {
    ui = ui.with_title(title.clone());
}
if let Some(seconds) = cli.timeout.filter(|seconds| *seconds > 0) {
    ui = ui.with_timeout(Duration::from_secs(seconds));
}

// Only a completed session has an answer to write.
match ui.run_tui()? {
    SessionOutcome::Completed(value) => {
        if let Some(options) = output_settings.as_ref() {
            options.write(&value)?;
        }
    }
    SessionOutcome::Cancelled => std::process::exit(130),
    SessionOutcome::TimedOut => std::process::exit(4),
}
```

This means embedding projects can reproduce the CLI flow verbatim or replace the
front-end entirely (e.g., build a custom CLI or GUI) while reusing the same I/O
and validation pipeline.

A custom `Frontend` receives the deadline as `FrontendContext::deadline` and
must enforce it itself — the core prepares the context but cannot interrupt a
frontend's own event loop. `FrontendContext::time_remaining()` returns the
remaining budget (saturating at zero) for the countdown display, and
`format_budget()` renders a duration the way the announcements do.

## 9. Feature Flags

| Feature                            | Effect                                                            |
| ---------------------------------- | ----------------------------------------------------------------- |
| `json`                             | Enables JSON parsing/serialization and JSON format probes.        |
| `yaml`                             | Adds YAML parsing/serialization via `serde-saphyr`.               |
| `toml`                             | Adds TOML parsing/serialization via `toml`.                       |
| `web`                              | Enables the browser UI subcommands and the embedded HTTP runtime. |
| `full`                             | Convenience feature: enables `json`, `yaml`, `toml`, and `web`.   |
| `remote-schema`                    | Enables HTTP(S) schema loading through `reqwest`.                 |
| default (`full` + `remote-schema`) | Matches the convenience-oriented CLI build shipped to end users.  |

`DocumentFormat::available_formats()` obeys the same feature matrix, so both the
CLI and host applications automatically reflect build-time capabilities. At
least one of `json`, `yaml`, or `toml` must remain enabled.

## 10. Operational Tips

- Pass one stream as literal JSON/YAML/TOML text when both schema and config
  would otherwise require stdin; the executable only reads stdin once. File-like
  specs that miss on disk now report a file-loading error instead of silently
  falling back to inline parsing.
- Prefer explicit extensions for outputs—format inference uses the first file’s
  suffix, and mismatches across files are rejected.
- Combine `-o -` with file outputs to tee the result into CI logs while still
  writing to disk.

## 11. Web Mode

When built with the `web` feature (enabled by default), `schemaui-cli` exposes a
`web` subcommand that proxies the library's browser UI helpers:

```bash
schemaui web \
  --schema ./schema.json \
  --config ./defaults.json \
  --host 127.0.0.1 --port 0 \
  -o -
```

The command reuses the same schema/config pipeline as the TUI flow, then calls
`schemaui::web::session::bind_session` to embed the static assets and APIs from
the crate. The terminal prints the bound address (port `0` selects a random free
port). Hit **Save** to persist edits without leaving, or **Save & Exit** to shut
down the temporary server and emit the resulting JSON through the configured
outputs.

Flags specific to the subcommand:

| Flag            | Description                                 |
| --------------- | ------------------------------------------- |
| `--host <IP>`   | Bind address for the temporary HTTP server. |
| `--port <PORT>` | Bind port (`0` requests an ephemeral port). |

All other arguments (`--schema`, `--config`, `--output`, etc.) behave exactly
like the TUI mode—either inlined or file-backed specs, multiple destinations,
and the same diagnostics.

With these patterns you can script `schemaui` confidently in CI/CD pipelines or
developer tooling.

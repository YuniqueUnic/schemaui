# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> CLI-specific release notes now live under `schemaui-cli/CHANGELOG.md`.









































## [0.18.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.17.1...schemaui-v0.18.0) - 2026-12-01


### Breaking Changes

- **tui:** **BREAKING** unify rich previews and modal transitions ([#218](https://github.com/YuniqueUnic/schemaui/pull/218))([#218](https://github.com/YuniqueUnic/schemaui/pull/218), @YuniqueUnic)




### Features

- **tui:** add rich controls and responsive native image previews ([#214](https://github.com/YuniqueUnic/schemaui/pull/214))([#214](https://github.com/YuniqueUnic/schemaui/pull/214), @YuniqueUnic)

- **rich:** support image figures in fields and options ([#219](https://github.com/YuniqueUnic/schemaui/pull/219))([#219](https://github.com/YuniqueUnic/schemaui/pull/219), @YuniqueUnic)

- **tui:** bind contextual keys to field and host commands ([#220](https://github.com/YuniqueUnic/schemaui/pull/220))([#220](https://github.com/YuniqueUnic/schemaui/pull/220), @YuniqueUnic)








### Refactors

- **web:** split App.tsx along its panes([#228](https://github.com/YuniqueUnic/schemaui/pull/228), @YuniqueUnic)








### Contributors

- @YuniqueUnic


## [0.17.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.17.0...schemaui-v0.17.1) - 2026-12-01






### Bug Fixes

- **web:** return focus to the control that opened an overlay([#226](https://github.com/YuniqueUnic/schemaui/pull/226), @YuniqueUnic)






### Refactors

- **draft:** close the staging file at the end of its scope([#225](https://github.com/YuniqueUnic/schemaui/pull/225), @YuniqueUnic)

- **web:** generate every shared TypeScript type with ts-rs([#225](https://github.com/YuniqueUnic/schemaui/pull/225), @YuniqueUnic)








### Contributors

- @YuniqueUnic


## [0.17.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.16.3...schemaui-v0.17.0) - 2026-12-01

### Breaking Changes

- `SessionOutcome` gains `Cancelled`; exhaustive matches must handle it([#222](https://github.com/YuniqueUnic/schemaui/pull/222), @YuniqueUnic)




### Features

- **cli:** keep per-workspace records with the record: endpoint([#222](https://github.com/YuniqueUnic/schemaui/pull/222), @YuniqueUnic)

- let a session end without an answer([#222](https://github.com/YuniqueUnic/schemaui/pull/222), @YuniqueUnic)




### Bug Fixes

- **io:** say where a document failed to parse([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)

- **yaml:** read and write YAML with serde-saphyr([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)

- **io:** stop adding a blank line to YAML and TOML outputs([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)

- **yaml:** quote multiline strings that start with a tab([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)








### Tests

- remove the Node/Puppeteer browser suite that no longer runs([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)




### Build and CI

- submit validated WinGet manifests for CLI releases ([#217](https://github.com/YuniqueUnic/schemaui/pull/217))([#217](https://github.com/YuniqueUnic/schemaui/pull/217), @YuniqueUnic)




### Other

- **deps:** refresh dependencies and move CI to Node 26([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)


### Contributors

- @YuniqueUnic


## [0.16.3](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.16.2...schemaui-v0.16.3) - 2026-10-19






### Bug Fixes

- preserve untouched optional, null, and map/variant values when editing documents ([#209](https://github.com/YuniqueUnic/schemaui/pull/209))([#209](https://github.com/YuniqueUnic/schemaui/pull/209), @YuniqueUnic)

- **web:** style markdown tables, isolate test drafts, and handle lost connection ([#210](https://github.com/YuniqueUnic/schemaui/pull/210))([#210](https://github.com/YuniqueUnic/schemaui/pull/210), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.16.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.16.1...schemaui-v0.16.2) - 2026-09-24






### Bug Fixes

- **wasm:** enable the mermaid renderer by default and unbreak it on wasm32([#200](https://github.com/YuniqueUnic/schemaui/pull/200), @YuniqueUnic)

- **web-ui:** size figures through the interaction wrapper; speak one i18n([#200](https://github.com/YuniqueUnic/schemaui/pull/200), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.16.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.16.0...schemaui-v0.16.1) - 2026-09-24






### Bug Fixes

- **web-ui:** keep select triggers text-only and cover the flows end-to-end([#198](https://github.com/YuniqueUnic/schemaui/pull/198), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.16.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.15.0...schemaui-v0.16.0) - 2026-09-23




### Features

- **rich:** render schema-authored figures, prose and diagrams([#194](https://github.com/YuniqueUnic/schemaui/pull/194), @YuniqueUnic)

- **web-ui:** consume rich content with figures, hover previews and a mermaid editor([#194](https://github.com/YuniqueUnic/schemaui/pull/194), @YuniqueUnic)














### Contributors

- @YuniqueUnic


## [0.15.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.14.1...schemaui-v0.15.0) - 2026-09-21




### Features

- contract v1 + theme + draft + pluggable frontend([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)

- **wasm:** add schemaui-wasm crate and the wasm_core pure layer (P4)([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)

- **playground:** static WASM Playground with a two-transport SPA (P5)([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)

- **playground:** wide side-by-side layout, its own theme toggle, and Back navigation([#190](https://github.com/YuniqueUnic/schemaui/pull/190), @YuniqueUnic)






### Documentation

- document the v1 contract, theming, pluggable frontends, wasm, Playground and Edge API([#190](https://github.com/YuniqueUnic/schemaui/pull/190), @YuniqueUnic)






### Tests

- **web:** guard the example theme and frontend files against drift([#190](https://github.com/YuniqueUnic/schemaui/pull/190), @YuniqueUnic)






### Other

- **web:** rebuild the embedded SPA artifact([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)


### Contributors

- @YuniqueUnic


## [0.14.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.14.0...schemaui-v0.14.1) - 2026-09-19






### Bug Fixes

- **ci:** keep the Gitee mirror in the order and shape a visitor expects(@YuniqueUnic)

- **packaging:** stop shipping node_modules in the published crate(@YuniqueUnic)




### Documentation

- **scripts:** list the Gitee mirror script alongside the other sync scripts(@YuniqueUnic)








### Build and CI

- **scripts:** demand GITEE_TOKEN instead of failing halfway(@YuniqueUnic)




### Contributors

- @YuniqueUnic


## [0.14.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.13.0...schemaui-v0.14.0) - 2026-09-18




### Features

- **ui-ast:** parse x-control, x-slider-marks and range bounds into the AST(@YuniqueUnic)

- **web:** draw the controls the schema asks for(@YuniqueUnic)




### Bug Fixes

- make the session deadline visible, and cut the Web UI back to one status line(@YuniqueUnic)




### Documentation

- controls gallery example, new screenshots, README refresh(@YuniqueUnic)










### Contributors

- @YuniqueUnic


## [0.13.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.12.4...schemaui-v0.13.0) - 2026-09-17




### Features

- **ui-ast:** add x-visible-when and x-multiline presentation hints([#173](https://github.com/YuniqueUnic/schemaui/pull/173), @YuniqueUnic)






### Documentation

- move agent skill to a2ui-ask repo, promote Web UI, fix -o usage








### Build and CI

- **web:** rebuild embedded bundle([#173](https://github.com/YuniqueUnic/schemaui/pull/173), @YuniqueUnic)




### Contributors

- @YuniqueUnic


## [0.12.4](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.12.3...schemaui-v0.12.4) - 2026-08-13






### Bug Fixes

- omit object nulls in TOML preview([#163](https://github.com/YuniqueUnic/schemaui/pull/163), @YuniqueUnic)




### Documentation

- clarify CLI/Web surfaces and add Web UI screenshot(@YuniqueUnic)










### Contributors

- @YuniqueUnic


## [0.12.3](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.12.2...schemaui-v0.12.3) - 2026-07-10






### Bug Fixes

- add resizable columns and collapsible panels in App component([#152](https://github.com/YuniqueUnic/schemaui/pull/152), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.12.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.12.1...schemaui-v0.12.2) - 2026-05-21






### Bug Fixes

- implement scoped default value application for JSON Schema references([#139](https://github.com/YuniqueUnic/schemaui/pull/139), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.12.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.12.0...schemaui-v0.12.1) - 2026-05-13






### Bug Fixes

- **keymap:** add new shortcut contexts and actions for enhanced UI interaction([#135](https://github.com/YuniqueUnic/schemaui/pull/135), @YuniqueUnic)






### Refactors

- **build:** move validate_unique_ids to shared module([#135](https://github.com/YuniqueUnic/schemaui/pull/135), @YuniqueUnic)








### Contributors

- @YuniqueUnic


## [0.12.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.11.1...schemaui-v0.12.0) - 2026-05-01


### Breaking Changes

- **deps:** **BREAKING** remove schemars and h2 dependencies, update indexmap([#125](https://github.com/YuniqueUnic/schemaui/pull/125), @YuniqueUnic)






### Bug Fixes

- **web:** add configurable title to frontend output message([#127](https://github.com/YuniqueUnic/schemaui/pull/127), @YuniqueUnic)






### Refactors

- **ui_ast:** add builder tests and refactor module structure([#125](https://github.com/YuniqueUnic/schemaui/pull/125), @YuniqueUnic)

- dependencies and features for web-types support([#125](https://github.com/YuniqueUnic/schemaui/pull/125), @YuniqueUnic)

- **build:** remove unused tokio dependency from schemaui crate([#125](https://github.com/YuniqueUnic/schemaui/pull/125), @YuniqueUnic)

- **cli:** replace eyre with anyhow for error handling([#126](https://github.com/YuniqueUnic/schemaui/pull/126), @YuniqueUnic)








### Contributors

- @YuniqueUnic


## [0.11.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.11.0...schemaui-v0.11.1) - 2026-04-30






### Bug Fixes

- make terminal UI dependencies optional([#123](https://github.com/YuniqueUnic/schemaui/pull/123), @YuniqueUnic)












### Contributors

- @YuniqueUnic


## [0.11.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.10.3...schemaui-v0.11.0) - 2026-04-30


### Breaking Changes

- **examples:** **BREAKING** use unwrap_or_default instead of explicit enum value([#121](https://github.com/YuniqueUnic/schemaui/pull/121), @YuniqueUnic)






### Bug Fixes

- add comprehensive feature flag support and TUI artifacts([#121](https://github.com/YuniqueUnic/schemaui/pull/121), @YuniqueUnic)












### Other

- **deps:** update core-foundation and remove unused dependencies([#121](https://github.com/YuniqueUnic/schemaui/pull/121), @YuniqueUnic)


### Contributors

- @YuniqueUnic


## [0.10.3](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.10.2...schemaui-v0.10.3) - 2026-04-30






### Bug Fixes

- show item titles for composite array in web ui([#117](https://github.com/YuniqueUnic/schemaui/pull/117), @cconverse711)

- **cli:** improve file loading behavior for missing paths([#119](https://github.com/YuniqueUnic/schemaui/pull/119), @YuniqueUnic)

- **tui:** add display value with limit functionality for collection components([#119](https://github.com/YuniqueUnic/schemaui/pull/119), @YuniqueUnic)












### Contributors

- @YuniqueUnic

- @cconverse711


## [0.10.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.10.1...schemaui-v0.10.2) - 2026-04-27






### Bug Fixes

- **cli:** restore version support with clap([#112](https://github.com/YuniqueUnic/schemaui/pull/112), @YuniqueUnic)

- **schema:** preserve root definitions in composite overlays([#113](https://github.com/YuniqueUnic/schemaui/pull/113), @YuniqueUnic)












### Contributors

- @YuniqueUnic

- @cconverse711


## [0.10.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.10.0...schemaui-v0.10.1) - 2026-04-26

### Fixed

- overlay input truncation fix

### Other

- Adjust content width calculation in fields.rs

## [0.10.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.9.0...schemaui-v0.10.0) - 2026-04-24

### Fixed

- *(ui)* add key-value renderer component for DNS hosts configuration
- *(ui)* add support for $defs-backed schema resolution in composite variants
- add nullable field support and async web frontend

## [0.9.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.8.0...schemaui-v0.9.0) - 2026-04-23

### Fixed

- add section description header in EditorBody component

### Other

- [**breaking**] add description option to CLI and update SchemaUI API
- [**breaking**] enhance SchemaUI with flexible input handling and improved API

## [0.8.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.7.2...schemaui-v0.8.0) - 2026-04-18

### Fixed

- *(cli)* add shell completion support with argh_complete

### Other

- *(ui-ast)* add support for opaque object schemas with allOf references
- [**breaking**] replace clap with argh for CLI argument parsing
- *(cli)* [**breaking**] add config schema auto-detection and remote schema loading

## [0.7.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.7.1...schemaui-v0.7.2) - 2026-04-17

### Fixed

- enhance layout explorer and status bar components

### Other

- Refactor app layout with new Panel and SegmentedControl components

## [0.7.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.7.0...schemaui-v0.7.1) - 2026-04-03

### Fixed

- *(workflow)* add cargo-release-tag workflow for GitHub releases

### Other

- *(sync-install-docs)* add deno fmt normalization and improve comparison logic
- add automated CLI installation documentation sync
- add multi-platform distribution support with automated package management

## [0.7.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.6.1...schemaui-v0.7.0) - 2026-04-02

### Added

- *(core)* [**breaking**] add schema title and description support to frontend context

### Other

- *(keymap)* add automated shortcut documentation generation
- update roadmap to mark compile-time parsing features as complete
- *(keymap)* add contextual help bindings and improve keymap architecture
- *(tui)* add text component with cursor editing and undo/redo support

## [0.6.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.6.0...schemaui-v0.6.1) - 2026-04-02

### Fixed

- fix the composite component nested issue during selection
- *(web)* add comprehensive test suite for web frontend runtime
- *(cli)* add explicit subcommands and default to TUI mode

### Other

- enhance the web item render style to make value can be viewed when the item is a object which not a simple primitive type

## [0.6.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.5.0...schemaui-v0.6.0) - 2026-04-01

### Added

- preserve field and root declaration order in form schemas
- enhance StatusBar component with improved status handling and UI updates
- *(tui)* add comprehensive footer component with enhanced styling
- *(tui)* implement paginated help overlay with shortcut scrolling
- add support for recursive schema references in TUI generation
- *(precompile)* add PrecompiledUiBundle w/ fingerprint and TUI artifacts
- add UiAstBundle for sharing compiled UI artifacts between frontends
- *(cli)* add TUI snapshot generation command
- *(ui-ast)* add defaults and layout modules with tests
- *(web)* add compile-time session snapshot generation and embedding support
- *(tui)* add compile-time TUI form schema generation and precompilation support
- *(compile-time)* add compile-time UI AST generation and integration

### Other

- *(readme)* fix line wrapping in Chinese README documentation
- *(tui)* add invalid composite overlay test case
- *(schema)* [**breaking**] replace direct schema layout with UI AST pipeline
- [**breaking**] rename precompile terminology to artifact across codebase
- *(precompile)* rename PrecompiledUiBundle to UiArtifactBundle and add TuiArtifacts
- *(web)* add Deserialize derive to SessionResponse
- *(examples)* add precompile codegen and TUI examples
- *(precompile)* rename `compile_time` feature and module to `precompile`
- *(schema)* add compile-time TUI tests and refactor required field handling
- *(tui)* add layout section description to overlays
- *(tui)* add layout navigation support for TUI forms
- *(tui)* implement layout navigation support in form state
- *(web)* add UI layout generation and include in session response
- *(ui-ast)* add pointer indexing functionality
- *(web/ui)* update dependencies to latest versions
- *(web)* update build command to use embedded target

## [0.5.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.4.3...schemaui-v0.5.0) - 2026-03-28

### Added

- *(schema)* preserve reference annotations during resolution

### Other

- update deps

## [0.4.3](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.4.2...schemaui-v0.4.3) - 2025-12-03

### Added

- *(schemaui-cli)* add release profile optimizations

## [0.4.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.4.1...schemaui-v0.4.2) - 2025-12-03

### Added

- *(web)* Implement new exit behavior based on different conditions

### Fixed

- *(web)* fix preview language highlight

### Other

- *(web)* switch to embedded build mode for web UI compilation
- bump schemaui version from 0.4.0 to 0.4.1 in README examples
- *(web)* refactor app.tsx to clarify the state and application effect
- *(web)* update compiled CSS bundle with latest Tailwind styles
- *(web)* remove outdated compiled CSS bundle
- *(web)* update compiled CSS bundle with latest styles
- *(web)* refactor NodeRenderer with component contract pattern

## [0.4.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.3.3...schemaui-v0.4.0) - 2025-11-23

### Added

- *(tui)* add help overlay with keyboard shortcuts and validation errors, rename ui to backend in demo
- *(ui)* add variant selector popup for composite list entries with multiple variants

### Fixed

- *(tui)* prevent auto-creating new entry when deleting last item from composite list in overlay
- *(tui)* refactor focus navigation logic in form state
- *(tests)* enhance route schema and remove outdated overlay tests
- *(composite)* change anyOf behavior to return single value instead of array

### Other

- *(web)* improve array field editing with overlay support and fix composite list rendering
- *(deps)* upgrade jsonschema from 0.33.0 to 0.37 and update API usage
- *(readme)* replace demo GIF with asciinema recording and add animated signature header
- *(docs)* remove outdated fix report and update gitignore for architecture documentation
- *(tui/view)* fix rendering order to ensure popup always appears on top of overlay
- *(tui)* implement auto-save on exit and fix overlay save propagation to root form state
- *(tui)* add unit tests for FieldSchema display_label behavior and improve composite_list assertion clarity
- *(tui)* fix popup width calculation and improve composite list multi-choice handling for arrays
- *(ui_ast/tui)* promote plain object arrays to single-variant composites and improve variant title generation
- *(workflows)* migrate from npm to pnpm for web UI builds across all GitHub Actions workflows
- *(tui/app/overlay)* extract popup selection handling logic into dedicated popup_ops submodule
- *(tui/app/overlay)* extract overlay core and opening logic into dedicated submodules
- *(tui/app)* extract overlay input handling and list operations into dedicated submodules
- *(tui/app)* split overlay app module into focused submodules and extract validation logic
- *(tui/app)* extract overlay validation logic and add scalar array overlay test
- *(tui)* remove unused overlay code and clean up imports
- *(tui/app)* extract overlay management logic from runtime module into dedicated overlay/app submodule
- *(tui/app)* extract overlay editor logic into separate state and editor modules
- *(tests)* consolidate test modules under tui directory to match new module structure
- *(readme)* update architecture diagrams and API documentation to reflect tui module consolidation
- *(state)* remove form module and consolidate all state imports to tui::state
- *(form)* remove legacy form/ui module and migrate all UI store code to tui::state::ui_store
- *(lib)* remove app and presentation compatibility shims and migrate all imports to tui module
- *(domain)* remove domain module and migrate all imports to tui::model
- *(tui)* consolidate form state imports to use tui::state module
- *(tui/state)* consolidate domain imports to use tui::model module
- *(tui)* consolidate app and presentation modules into unified tui structure
- *(state)* migrate form state modules from src/form to src/tui/state
- *(schema)* remove domain/schema.rs and migrate form schema building to tui/model module
- *(core)* simplify frontend execution API and remove temporary re-exports
- *(core)* extract shared pipeline and introduce pluggable Frontend trait
- *(tui)* extract TUI session logic into dedicated module
- *(cli)* unify TUI and web frontends under common execution path with enhanced CLI options
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* rebuild web UI bundle with updated React dependencies
- *(dev)* add development guide and ignore log files
- *(form)* remove unused section_id field from test field schemas
- *(schema)* remove unused section_id field from FieldSchema and improve runtime configuration
- *(ui)* improve variant switching logic for oneOf/anyOf schemas
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* rebuild web UI bundle with updated React dependencies
- *(cli)* introduce modular CLI structure with TUI and web support
- *(composite)* enhance variant selector UI with descriptions and improved layout
- *(web)* rebuild web UI bundle with updated React dependencies
- *(web)* improve UI styling and remove redundant error toasts
- *(web)* rebuild web UI bundle with updated dependencies
- *(web)* rebuild web UI bundle with updated React dependencies

## [0.3.2](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.3.1...schemaui-v0.3.2) - 2025-11-16

### Fixed

- *(gitignore)* exclude node_modules directories recursively

## [0.3.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.3.0...schemaui-v0.3.1) - 2025-11-12

### Fixed

- fix build and ci to trigger the latest

### Other

- *(cd)* update upload-rust-binary-action configuration

## [0.3.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-v0.2.0...schemaui-v0.3.0) - 2025-11-12

### Added

- *(config)* add autocorrect and typos configuration files
- *(schemaui)* enhance TUI field rendering and navigation

### Fixed

- *(.github)* rename workflow directory from workflow to workflows
- *(gitignore)* update instructions exclusion pattern

### Other

- *(prek-checks)* remove unnecessary types from pull request trigger
- *(workflows)* add cargo registry token to release workflows
- Fix .gitignore for docs tracking
- *(workflows)* restrict prek checks to main branch only
- *(.gitignore)* update docs directory ignore patterns
- *(readme)* improve formatting and fix typos in README files
- *(runtime)* simplify status message formatting in overlay component
- *(tests)* restructure test modules and update visibility modifiers
- *(input)* refactor keymap handling with KeymapStore
- *(form)* replace FieldValue enum with FieldComponent trait

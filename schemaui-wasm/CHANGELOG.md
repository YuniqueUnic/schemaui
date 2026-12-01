# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]



## [0.3.1](https://github.com/YuniqueUnic/schemaui/compare/schemaui-wasm-v0.3.0...schemaui-wasm-v0.3.1) - 2026-12-01
















### Other

- updated the following local packages: schemaui




## [0.3.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-wasm-v0.2.0...schemaui-wasm-v0.3.0) - 2026-12-01

### Breaking Changes

- Every fallible export returns `Result<JsValue, JsError>` and throws an `Error` whose message is the full cause; JS callers that expected a thrown string read `err.message`([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)






### Bug Fixes

- **io:** say where a document failed to parse([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)












### Other

- **deps:** refresh dependencies and move CI to Node 26([#223](https://github.com/YuniqueUnic/schemaui/pull/223), @YuniqueUnic)


### Contributors

- @YuniqueUnic




## [0.2.0](https://github.com/YuniqueUnic/schemaui/compare/schemaui-wasm-v0.1.0...schemaui-wasm-v0.2.0) - 2026-09-24






### Bug Fixes

- **wasm:** enable the mermaid renderer by default and unbreak it on wasm32([#200](https://github.com/YuniqueUnic/schemaui/pull/200), @YuniqueUnic)












### Contributors

- @YuniqueUnic




## [0.1.0](https://github.com/YuniqueUnic/schemaui/releases/tag/schemaui-wasm-v0.1.0) - 2026-09-21




### Features

- **wasm:** add schemaui-wasm crate and the wasm_core pure layer (P4)([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)

- **playground:** static WASM Playground with a two-transport SPA (P5)([#187](https://github.com/YuniqueUnic/schemaui/pull/187), @YuniqueUnic)














### Contributors

- @YuniqueUnic

# ADR 0004: Build Pipeline

## Status

Accepted for the Phase 1 skeleton. Direct Cargo builds and a small CLI are in use.

## Options

1. Cargo + `wasm-bindgen-cli`/`wasm-pack`.
2. Trunk as a conventional development server and bundler.
3. A custom FastUI CLI orchestrating Cargo and tooling.

## Recommendation

Use Cargo as the source/build authority. In the prototype, use `wasm-pack` or `wasm-bindgen-cli`
for the smallest available tool boundary. Add FastUI CLI scaffolding only if it materially improves
the beginner setup. Defer Trunk unless its HTML and asset workflow becomes necessary.

No build wrapper is currently installed or implemented.

## Update: generated wasm-runtime app pipeline (Phase 9-11)

The minimal `fastui new` app remains a dependency-free `extern "C"` `cdylib` (no `wasm-bindgen-cli`).
A second, opt-in pipeline is now implemented for apps that call the Rust `fastui-runtime` /
`fastui-browser` / `fastui-router` / `fastui-worker` wasm wrappers: build `wasm32-unknown-unknown`
with Cargo, then run `wasm-bindgen-cli` 0.2.130 `--target web` to generate JS glue. This does not
add a FastUI-owned bundler; `wasm-bindgen-cli` is developer/CI tooling, not a runtime dependency.
The reference generated app is `tests/browser/apps/wasm-runtime`, built by `scripts/build-wasm-app.js`
(`npm run build:wasm-app`). Trunk is still not used. See `docs/wasm-runtime.md`.

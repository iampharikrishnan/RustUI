# FastUI Prototype Release Notes

## Status

This repository is a prototype spanning Phases 0 through 16. It is not a stable framework
release.

## Included

- Static HTML generation, `.fastui` parser/IR, and the Cargo build/dev CLI.
- Signals, effects, derived values, batching, and lifecycle cleanup.
- Direct DOM instructions and wasm helpers for text, attributes, properties, events, conditionals,
  lists, classes, and styles.
- Optional browser, routing, Worker, and PWA crates.
- Development diagnostics and production-gated inspection output.
- Runnable examples and documentation for installation, tutorial, APIs, guides, accessibility,
  performance, compatibility, troubleshooting, and contributing.
- Chromium Playwright coverage and a local Rust/Chromium benchmark report.

## Current validation

The local Chromium test suites cover static HTML/WASM activation and failure, native browser API,
router, Worker and accessibility smoke checks, and PWA install/cache/offline/update/failure
behavior. All examples parse/build in `npm run examples:check`.

These are not full end-to-end validations of the wasm runtime wrappers. Browser tests ran on one
local Chromium environment; Edge, Firefox, Safari, stable-runner performance, and constrained
hardware have not been tested.

## Known limitations

- Runtime DOM activation is not yet integrated end-to-end into generated applications.
- Browser class/style bindings and keyed list DOM identity are not browser-verified through the Rust
  runtime.
- Worker fallback behavior is application-owned; no automatic Worker fallback is provided.
- A failed Service Worker cache installation (`cache.addAll`) is not covered.
- SSR/hydration and mismatch recovery are intentionally deferred.
- External framework comparisons were not run because Solid, Svelte, and Leptos were not installed.
- The benchmark report is local descriptive data, not a performance claim or stable regression
  threshold.
- Expressions remain opaque parser text and are not type-checked.

## Verification commands

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
cargo check --workspace --target wasm32-unknown-unknown
npm run examples:check
npm run docs:check-links
npm run test:browser
npm run test:forms
npm run test:browser-apis
npm run test:router
npm run test:worker
npm run test:a11y
npm run test:performance
npm run test:pwa
npm run benchmark
```

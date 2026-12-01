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

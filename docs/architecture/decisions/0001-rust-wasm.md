# ADR 0001: Rust and WebAssembly

## Status

Accepted for repository Phase 0.

## Context

FastUI is required to be written primarily in Rust and compile for the browser through WASM.

## Decision

Use Rust stable and the `wasm32-unknown-unknown` target. Keep browser interoperability behind
thin dependencies and generated code rather than introducing a browser runtime abstraction.

## Consequences

- Cargo is the package/build foundation.
- Browser features require explicit wasm-bindgen/web-sys integration.
- Native Rust code must remain separable from browser-only code.

# Phase 0 Ecosystem Research

This is a reconnaissance summary, not a dependency endorsement or performance comparison.

## Rust/UI patterns

| Project | Relevant pattern observed | FastUI implication |
|---|---|---|
| Leptos | Fine-grained signals and `view!` macro syntax | Strong evidence that macro-based Rust syntax can hide DOM generation while preserving fine-grained updates |
| Dominator | Rust DOM-builder macros and signal/DOM integration | Demonstrates direct DOM and typed binding patterns, but a broad dependency/runtime should not be copied wholesale |
| Sycamore | Rust reactive components and generated reactive views | Supports fine-grained reactivity and compiler-assisted/macros, while keeping component ergonomics |
| Fusor | Available as a Rust framework/experimental ecosystem entry | Limited public docs reviewed; postpone conclusions until source/API review in a later dependency-specific task |
| Silkenweb | Fine-grained `futures_signals`, pure-Rust API, SSR/hydration examples | Useful evidence for thin native DOM APIs and optional SSR; its futures dependency may be too broad for core |
| Svelte | Compiler-oriented component compilation and direct DOM updates | Supports the compiler-first goal; FastUI can retain Rust conventions instead of JavaScript semantics |
| Solid | Fine-grained JSX and explicit effect-like update model | Confirms fine-grained binding and targeted updates as useful compiler/runtime techniques |

Sources:

- https://leptos.dev/
- https://docs.rs/dominator/latest/dominator/
- https://sycamore-rs.netlify.app/docs/v0.9/
- https://docs.rs/fusor/latest/fusor/
- https://docs.rs/silkenweb/latest/silkenweb/
- https://svelte.dev/docs

## Crate and dependency conclusions

- `wasm-bindgen` and `web-sys` are the baseline ecosystem boundary for Rust-to-DOM calls.
- `js-sys` may be useful for selected standard JavaScript values, but should not be added until a concrete need exists.
- A custom macro or parser may be preferable to treating a large framework runtime as mandatory core.
- `futures` and async reactors are not justified as core state infrastructure.
- Routing, PWA, Workers, and SSR must remain opt-in or build-time selected.
- Dependency size and compile-time cost must be reviewed before adding every crate.

## Toolchain conclusions

- Rust stable, rustfmt, clippy, and Cargo are available.
- `wasm32-unknown-unknown` is now installed.
- Edge and Chrome are available for browser testing.
- `wasm-pack`, `trunk`, `wasm-bindgen-cli`, and `cargo-leptos` are not installed.
- pnpm is not installed; npm is available, but Node tooling should not become the runtime or build requirement for core Rust-only applications.

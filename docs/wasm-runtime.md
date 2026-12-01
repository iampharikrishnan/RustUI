# Wasm runtime integration

A minimal `fastui new` app ships a tiny `extern "C"` loader and does **not** require extra tools.
Applications that call FastUI's Rust reactive runtime and optional wasm wrappers need the
`wasm-bindgen` JS-glue generator in addition to Cargo.

## Prerequisites

- Rust `wasm32-unknown-unknown` target.
- `wasm-bindgen-cli` **0.2.130** matching the `wasm-bindgen` crate version:

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

## What you can call from wasm

These crates are `wasm32`-targeted and expose thin native bindings (no custom framework runtime on
top of them):

- `fastui-runtime`: `signal`, `batch`, `Effect`, `Derived`, `Component`, and `fastui_runtime::dom`
  (`create_element`, `create_text`, `bind_text`, `bind_attribute`, `bind_property`,
  `bind_boolean_property`, `bind_class`, `bind_style`, `EventBinding`, `ConditionalBinding`,
  `KeyedListBinding`, `TextListBinding`). Keep returned `Effect`/`*Binding` handles alive; dropping
  them disposes the binding.
- `fastui-browser` (opt-in): `fetch::Request::text` (+ `abort`), `fetch::timer::{Timeout,Interval}`,
  `fetch::storage::{get,set,remove}`, `fetch::events::Listener` (cleanup on drop),
  `fetch::events::observers::{ObserverHandle, disconnectable, mutation}`. There is no custom
  networking/cache/storage engine.
- `fastui-router` (opt-in): `match_route`, `split_location`, `parse_query`, `LazyRoute`, and
  `fastui_router::browser::{current_location, push, replace, back, forward, PopStateListener}`.
- `fastui-worker` (opt-in): `WorkerRequest`, `WorkerResult`, and
  `fastui_worker::browser::WorkerHandle::{spawn, post, post_with_transfer, terminate}`. No automatic
  worker creation; callers provide a synchronous fallback when `Worker` is unavailable.

## Batching

`fastui_runtime::batch(|| { ... })` defers effect re-runs until the outermost batch ends and
deduplicates effects by first-invalidation order. In a generated app this reduces DOM updates for
multi-write update cycles; see [benchmarks](benchmarks/methodology.md) and
`docs/benchmarks/runtime-batching.json` (measured in Chromium; local, not a stable-runner result).

## Building

A `wasm-bindgen` app is a `cdylib`. Build then generate glue:

```sh
cargo build --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir dist/pkg <crate>_bg.wasm
```

A reference generated app + Playwright coverage lives at
`tests/browser/apps/wasm-runtime` (built by `npm run build:wasm-app`, tested by
`npm run test:wasm-runtime`, benchmarked by `npm run benchmark:runtime`).

## Unsafe HTML

FastUI escapes text and attributes by default and emits diagnostics for unsafe `innerHTML` /
`outerHTML` constructs. There is **no** explicit unsafe raw-HTML escape hatch in the current
runtime; see [known limitations](known-limitations.md).

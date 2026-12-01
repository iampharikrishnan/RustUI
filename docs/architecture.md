# Architecture Overview

FastUI is a Rust/WASM UI prototype built around static HTML, direct DOM operations, and optional
browser capabilities. The design prioritizes browser-owned behavior over framework-owned rendering
infrastructure.

## Build-time path

1. `fastui-cli` reads `app.fastui` and invokes the `fastui-compiler` parser.
2. The compiler builds a small markup IR, reports supported static dependencies and unsafe
   constructs, then applies provable literal folding and `{#if false}` elimination.
3. Static HTML is emitted into the `<!--fastui-static-->` slot before the application starts.
4. The compiler can also lower markup into direct DOM instructions; the CLI's current generated
   hello-world app does not yet execute the complete reactive instruction stream.

## Runtime path

`fastui-runtime` provides typed signals, dynamically tracked effects, explicit synchronous batching,
derived values, lifecycle cleanup, and wasm-only DOM helpers. It does not contain a Virtual DOM,
runtime template parser, general diff engine, or background scheduler. `KeyedListBinding` is an
optional direct DOM helper; its keyed diff planner is unit-tested, while browser identity behavior
through the Rust binding remains unverified.

## Optional crates and browser responsibilities

- `fastui-browser`: thin Fetch, timer, storage, event, and observer helpers.
- `fastui-router`: route matching and native History integration.
- `fastui-worker`: explicit dedicated Worker creation and message lifecycle.
- `fastui-pwa`: build-time manifest, asset manifest, Service Worker, and registration output.

These features must remain opt-in. The browser continues to own CSS, style calculation, layout,
paint, compositing, networking, history infrastructure, and DOM event dispatch. Current browser
API/router/Worker suites mostly test native browser behavior; they do not prove the wasm wrappers
inside generated applications.

## Deferred and accepted decisions

- Static HTML remains the default initial-render path; full SSR/hydration is deferred in
  [ADR 0006](./architecture/decisions/0006-ssr-hydration.md).
- Direct DOM bindings use thin `wasm-bindgen`/`web-sys` APIs per
  [ADR 0002](./architecture/decisions/0002-direct-dom.md).
- Playwright is developer/CI tooling, not an application dependency; wasm-specific browser test
  execution remains a gap in [ADR 0005](./architecture/decisions/0005-test-harness.md).
- Local performance measurements and their limitations are documented in the
  [Phase 15 report](./benchmarks/phase15-report.md).

# Known Limitations

## Implementation

- `.fastui` expressions are retained as opaque text; Rust expression parsing/type-checking is not
  implemented.
- Static HTML generation, DOM instructions, and wasm DOM helpers exist, but generated applications
  do not yet execute the complete FastUI reactive binding runtime end-to-end.
- `TextListBinding` replaces its text nodes. `KeyedListBinding` and keyed diff planning exist, but
  keyed DOM identity has not been validated in a browser through the Rust binding.
- The wasm `fastui-browser`, `fastui-router`, and `fastui-worker` APIs compile, but current browser
  API/router/Worker smoke tests primarily exercise native browser APIs rather than those wasm
  wrappers.
- Full SSR/hydration and mismatch recovery are deferred.

## Verification

- Chromium 158.0.8127.88 on the local Windows development machine passed 10 Playwright test cases
  across the browser specs, including static/WASM activation, native API/router/Worker/accessibility
  smoke checks, and the PWA lifecycle.
- PWA first install/cache population, offline shell/assets/fallback, cache update/stale-cache
  cleanup, and blocked Service Worker registration are covered by `npm run test:pwa`.
- The accessibility suite is a smoke test, not an axe-based audit or a manual review of all
  example workflows.
- Edge is installed but untested. Firefox was not found and Safari was not probed.
- Local timing data is not a stable CI, mobile, constrained-hardware, or cross-browser baseline.
- Solid, Svelte, and Leptos were not installed and were not benchmarked.
- Browser class/style bindings, keyed list DOM identity, and wasm wrapper integration remain
  unverified in a browser.
- A failed Service Worker cache installation (`cache.addAll`) is not currently browser-tested.

## Performance

No performance superiority is claimed. The report contains local sample distributions for a small
hello-world artifact, Rust batching, browser-native DOM operations, navigation, Workers, and PWA
loads. It is not a full compiled FastUI application or a framework comparison. See
[the benchmark report](./benchmarks/phase15-report.md).

## Optional modules

Browser, router, Worker, and PWA support are separate crates/artifacts. PWA output is opt-in. The
optional Worker crate does not create workers automatically or provide an automatic synchronous
fallback; applications choose when to offload and how to handle unavailable Workers.



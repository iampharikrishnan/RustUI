# Reference

## Syntax summary

| Construct | Example | Notes |
|---|---|---|
| Static element | `<main class="app">Hi</main>` | Emitted to static HTML |
| Dynamic text | `{count}` | Omitted in static HTML; bound at runtime |
| Dynamic attribute | `class={theme}` | Updates element attribute |
| DOM property | `prop:disabled={locked}` | Sets JS property |
| Event handler | `on:click={increment}` | Attaches native DOM listener |
| Conditional | `{#if ready}...{/if}` | `{#if false}` eliminated by optimizer |
| List | `{#for item in items}...{/for}` | Lowered to `DomInstruction::BindFor` |
| Component | `<Card title="Hi">...</Card>` | Uppercase tag name; children static-rendered |

## Feature support matrix

| Feature | Crate | Status | Optional? |
|---|---|---|---|
| `.fastui` parser & IR | `fastui-compiler` | Prototype | Build-time |
| Static HTML & literal folding | `fastui-compiler` | Prototype | Build-time |
| Signals, Effects, Derived, Batch | `fastui-runtime` | Prototype | Core |
| Direct DOM & Keyed List bindings | `fastui-runtime::dom` | Prototype | Core (`wasm32`) |
| Fetch, Timers, Storage, Observers | `fastui-browser` | Prototype | Yes |
| Route matching & History API | `fastui-router` | Prototype | Yes |
| Dedicated Web Workers | `fastui-worker` | Prototype | Yes |
| Manifest & Service Worker | `fastui-pwa` | Prototype | Yes |
| Full SSR & hydration | — | Deferred ([ADR 0006](./architecture/decisions/0006-ssr-hydration.md)) | Yes |

## Browser compatibility

| Browser | Status | Notes |
|---|---|---|
| Chrome / Chromium (`158.0.8127.88`) | Tested (2026-12-01) | 10 Playwright test cases across 8 spec files and local benchmark run passed; see limitations |
| Microsoft Edge | Installed, not tested | Browser execution remains unverified |
| Firefox | Not installed locally | Standards-based WebAssembly/DOM APIs expected; unverified here |
| Safari | Not probed | Standards-based APIs expected; unverified here |

## FAQ

- **Does FastUI use a Virtual DOM?** No. Updates write directly to DOM nodes via `Effect` subscriptions.
- **Does `fastui-pwa` affect apps that don't use it?** No. Without `fastui-pwa.json`, `fastui build` generates zero PWA files and removes stale ones.
- **Why isn't SSR enabled?** Per [ADR 0006](./architecture/decisions/0006-ssr-hydration.md), static HTML covers build-time content without server/hydration complexity until a concrete server-first workload justifies it.

## Glossary

- **Signal:** Reactive state container (`signal(v)`) tracking reads automatically.
- **Effect:** Closure (`Effect::new(...)`) that reruns when signals it read change.
- **Derived:** Memoized computed signal (`derived(...)`) that notifies dependents only on value changes.
- **Batch:** Transaction (`batch(|| ...)`) coalescing multiple signal writes into one flush.
- **Static shell:** Build-time HTML rendered into `<!--fastui-static-->` before WASM loads.

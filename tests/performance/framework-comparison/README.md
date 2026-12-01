# Framework comparison: FastUI (wasm) vs normal web app (JS)

Separate sub-folder for a **performance test** comparing an app made with our framework against a
**normal web app with plain JavaScript** (no framework, no WASM).

## Layout

```
tests/performance/framework-comparison/
  fastui-app/      # generated FastUI app: wasm-bindgen + fastui-runtime (cdylib)
  vanilla-js/      # normal web app: plain JS, imperative DOM, no framework
  perf-report.json # generated output
```

## Equivalent workloads

Both apps render identical DOM and expose the same operations; measurements use identical
instrumentation. Workloads (15 samples each, headless Chromium, local single run):

- **payload**: total served bytes (FastUI includes generated `*_bg.wasm` + JS glue + `fastui-runtime`).
- **startupMs**: navigation → `body[data-activated=true]` (FastUI includes WASM download + init).
- **counterSet**: `set_count(i)` update latency + DOM mutations.
- **labelUpdate**: text update latency + DOM mutations.
- **listReverse**: keyed reverse of a 100-item list + DOM mutations.
- **listInsert**: insert keyed item + DOM mutations.

**Update latency** = synchronous work time (no `requestAnimationFrame` floor). **mutationCount** =
`MutationObserver` records. 

## Run

```sh
# Windows on this machine needs the GNU toolchain + wasm-bindgen-cli 0.2.130
$env:RUSTUP_TOOLCHAIN='stable-x86_64-pc-windows-gnu'
npm run perf:compare
```

## Honesty

- **Local single run on one machine; not a stable runner; no constrained hardware.**
- **No claim that FastUI is faster or smaller.** Recorded result: FastUI app has larger payload +
  slightly slower startup (WASM); update latency/mutations are ~comparable for these small
  workloads. See `perf-report.json`.
- Not a comparison against Solid/Svelte/Leptos/React; "normal web app with JS" = vanilla baseline.

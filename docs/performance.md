# Performance Guide

## How FastUI loads

1. The browser parses `index.html`, which already includes build-time static HTML from `app.fastui`.
2. Static content displays before WASM downloads or initializes.
3. `app.js` streams and instantiates `app.wasm`.
4. Optional Service Worker registration runs after page load and does not block the initial render.

The current hello-world build activates WASM but does not link the full FastUI reactive DOM runtime.
See [known limitations](./known-limitations.md) before interpreting the measurements below.

## Local measurements

The reproducible run is recorded in [phase15-report.json](./benchmarks/phase15-report.json). It
was collected on Windows 10 build 10.0.26300, an Intel Core i5-1035G1 @ 1.00 GHz with 8 logical
cores and 8 GB RAM, using Chromium 158.0.8127.88, Node 24.12.0, and Rust/Cargo 1.100.1.
The hello-world build used `wasm32-unknown-unknown`, release `opt-level = "z"`, LTO, one codegen
unit, and panic abort.

### Payload

| Artifact | Raw | Gzip | Brotli |
|---|---:|---:|---:|
| `index.html` | 384 B | 254 B | 168 B |
| `app.js` | 657 B | 348 B | 291 B |
| `app.wasm` | 96 B | 100 B | 81 B |

These are minimal example artifacts, not framework-only bytes or a representative compiled app.

### Startup and browser operations

| Workload | Samples | p50 | p95 |
|---|---:|---:|---:|
| Cold load through WASM activation | 10 | 96.903 ms | 147.555 ms |
| Warm reload through WASM activation | 10 | 61.599 ms | 80.106 ms |
| 1,000 text updates | 15 | 0.2 ms | 0.5 ms |
| 1,000 append/remove pairs | 15 | 0.7 ms | 0.8 ms |
| 500-item reverse, full replacement | 15 | 0.6 ms | 0.8 ms |
| 500-item reverse, keyed node reuse | 15 | 0.4 ms | 0.5 ms |

The list and DOM measurements use native browser DOM operations, not a compiled FastUI list binding.
The JavaScript heap reading after this fixture was 2,389,089 bytes; it is neither framework-only
nor a peak-memory measurement. The test also measured 1,000 history calls at 224.9 ms p50 / 309 ms
p95.

### Batching and Workers

In the Rust release benchmark, batching 1,000 writes to one effect reduced the median from
429 µs (1,001 effect runs) to 114.6 µs (2 runs, including the initial run). For 1,000 distinct
signals/effects, direct updates were 503.7 µs p50 and batching was 608.3 µs p50; batching is not
beneficial when effects cannot be coalesced.

Worker startup-to-first-message measured 8.8 ms p50 / 19.8 ms p95. Across four synthetic payload
and compute workloads, the Worker was not consistently faster end-to-end. One 512 KB / 2 million
iteration transfer case measured 1.2 ms p50 versus 2.1 ms on the main thread, but had only seven
samples and high main-thread variance. The 20 million iteration case was faster on the main thread
(9.6 ms vs 10.5 ms with transfer). Do not treat these results as a general break-even threshold.
Workers can still improve responsiveness by moving work off the UI thread.

PWA startup-to-WASM-activation measured 129.255 ms p50 / 159.033 ms p95 for uncontrolled first
loads and 81.118 ms p50 / 163.628 ms p95 for controlled repeat loads (five samples each). The
distributions overlap; no performance improvement is claimed.

## Practical guidance

- Avoid interleaving DOM reads (`offsetHeight`, `getBoundingClientRect`) and writes inside effects.
- Batch multiple writes when they invalidate the same effects; batching distinct effects may add
  overhead.
- Use keyed list updates when node identity matters, and profile the actual application workload.
- Use Workers for responsiveness or large sustained compute, not because Worker execution is
  automatically faster.
- CSS, layout, paint, compositing, networking, and browser caches remain browser-owned.
- WASM is not automatically faster than JavaScript; DOM work still crosses into the browser's DOM
  implementation.

## Reproduce and profile

Run `npm run benchmark` to rebuild the report. It reports small local sample distributions and is
not a timing gate. Browser suites and the benchmark server share port 4173; run them sequentially.
Use Chrome/Edge DevTools Performance and Memory panels for application profiling. Include OS, CPU,
browser version, release profile, workload, and repeated median/p95 numbers when reporting an
issue.

Solid, Svelte, and Leptos were not installed in the measured environment. Firefox/Safari and
constrained hardware were not tested. See the [benchmark report](./benchmarks/phase15-report.md)
for methodology and limitations.

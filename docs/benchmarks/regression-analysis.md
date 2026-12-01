# Phase 15 regression analysis

Analysis of recorded local measurements (`docs/benchmarks/phase15-report.json`,
`docs/benchmarks/runtime-batching.json`, `docs/benchmarks/methodology.md`). This is a single local
run on one Windows x64 machine; it is **not** a stable-runner baseline and makes no framework
comparison claims.

## What was measured

- Artifact payload (raw/gzip/Brotli) for the minimal hello-world app.
- Cold/warm Chromium startup to WASM activation.
- Native DOM operation timings (text update, append/remove, conditional toggle, keyed vs full-replace list reorder, `pushState`).
- JS heap.
- Rust scheduler: `direct1000Updates1Effect` vs `batched1000Updates1Effect`.
- Worker startup + payload/compute break-even.
- PWA controlled/uncontrolled load.
- **Generated FastUI-runtime app:** browser batching vs direct updates (effect-run count + wall time).

## Findings

1. **Batching reduces work only in specific shapes — not universally.** For N writes to one signal
   read by one effect in a cycle, `batch(...)` collapses redundant re-runs (Rust `bench_scheduler`
   `direct1000Updates1Effect` effectRuns=1001 vs `batched1000Updates1Effect`=2 incl. initial, and
   lower p50; generated-app browser measurement `effectRuns` N -> 1, lower wall time). Ordering is
   first-invalidation order; no duplicate updates within a cycle. **But** `direct1000Signals1000Effects`
   vs `batched1000Signals1000Effects` show effectRuns=2000 in both and batching was slightly slower
   in this local run: batching cannot reduce total effect work when every signal triggers disjoint
   effects. No universal "batching is always faster" claim is made.
2. **No evidence-based regression found** in this single local run. We did **not** optimize any
   hotspot: there is no stable-runner baseline to show a regression, and no hotspot exceeds noise
   on this hardware. (`batched1000Signals1000Effects` being slightly slower is within noise on this
   hardware but is recorded, not hidden.)
3. **Worker is not always worthwhile.** Break-even scenarios are recorded; small payloads + no
   compute do not justify a worker. (Matches `docs/workers.md`.)
4. **Keyed reorder reuses nodes.** Keyed list reorder is cheaper than full replacement in the local
   fixture and preserves node identity (verified in Chromium; see `tests/browser/wasm-runtime.spec.js`).

## Optimizations applied

None. Per the rule "optimize only evidence-based hotspots," no code was changed; existing keyed
diffing + batching already avoid redundant DOM work. Further optimization requires a stable runner.

## Limitations

- Local Windows x64 headless Chromium (+ Microsoft Edge smoke); not constrained hardware.
- No stable CI runner; timings are distributions, not gates.
- No external framework (Solid/Svelte/Leptos) comparison in this environment.


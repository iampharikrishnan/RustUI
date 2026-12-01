# Initial Benchmark Methodology

## Status

No baseline or comparison measurements have been run. This document defines a reproducible
methodology; it contains no performance results or claims.

## Environment record

Every run must record:

- FastUI commit and dirty/untracked state
- Browser name and exact version
- Operating system and build
- CPU model
- Memory capacity
- Rust, Cargo, wasm-bindgen, wasm-pack/Trunk, and Node/npm versions
- Release/debug profile and optimization settings
- Network/throttling condition
- Cold/warm state
- WASM features and browser flags

## Workloads

Phase 0 proposes these standard fixtures:

1. Minimal hello-world
2. Static large page
3. Counter
4. Form with multiple bindings
5. Conditional region
6. Large-list initial render
7. List insertion/removal/reorder
8. Many independent signals
9. Frequent updates
10. Navigation
11. API-driven data update
12. PWA first/repeat load
13. Worker workload with and without offloading

## Metrics

- HTML/CSS/JavaScript/WASM raw, gzip, and Brotli bytes
- Framework bytes separated from application bytes
- WASM download and compilation
- Bootstrap initialization
- Initial HTML display and first interaction
- DOM mutation count
- Update median/p50/p95/p99 and distribution
- CPU time
- Memory
- Navigation and worker overhead

## Comparison method

Use comparable semantics and workloads against Vanilla JS, Solid, Svelte, and selected Rust
frameworks where feasible. Publish source commits/versions, build settings, limitations, and
sample size. Never compare unlike development/prod settings or cherry-pick a single run.

## Phase 8 release measurement

Build profile:

- Cargo release profile
- `opt-level = "z"`
- Thin-heavy optimization: `lto = true`
- `codegen-units = 1`
- `panic = "abort"`
- debug symbols stripped
- WASM target: `wasm32-unknown-unknown`
- Compression: Node.js built-in zlib, gzip level 9 and Brotli quality 11

Measured hello-world artifacts on the current Windows environment:

| File | Raw | Gzip | Brotli |
|---|---:|---:|---:|
| `index.html` | 385 bytes | 255 bytes | 157 bytes |
| `app.js` | 658 bytes | 348 bytes | 292 bytes |
| `app.wasm` | 96 bytes | 100 bytes | 81 bytes |

These are current reproducible release artifacts, not cross-browser or cross-device performance
claims. Framework/application byte separation is not meaningful for this minimal prototype,
because no compiled runtime binding is linked into the example.

## Phase 15 report command

Run:

```powershell
npm run benchmark
```

This writes `docs/benchmarks/phase15-report.json` with:

- Artifact raw/gzip/Brotli bytes
- Fixed workload names
- Platform and Node metadata
- Explicit not-measured fields
- Known limitations

Browser timing and framework comparisons require a separate browser harness and stable runner.

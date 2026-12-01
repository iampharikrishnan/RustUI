# Phase 15 Benchmark and Compatibility Report

## Status

Phase 15 has a reproducible deterministic payload scaffold, but browser timing and comparison
benchmarks are not complete.

## Environment

Record this report with the exact generated JSON:

- [phase15-report.json](./phase15-report.json)
- Node version and OS are generated automatically.
- Rust/Cargo versions must be added to each run record.
- Browser name/version, CPU, memory, and browser flags were not available.

## Payload measurements

The hello-world release artifacts were built and reported:

| File | Raw | Gzip | Brotli |
|---|---:|---:|---:|
| `index.html` | 385 bytes | 255 bytes | 157 bytes |
| `app.js` | 658 bytes | 348 bytes | 292 bytes |
| `app.wasm` | 96 bytes | 100 bytes | 81 bytes |

These bytes are release artifacts for the current minimal example. They do not represent a
compiled FastUI framework/runtime application.

## Workloads

The benchmark JSON defines 13 workload names from the test plan. Their browser implementations
are not yet present, so no timing or DOM mutation result is claimed.

## Measurements not completed

- WASM download and compilation time
- Runtime initialization
- First display and interaction
- Counter/update latency
- DOM mutation count
- Memory
- Navigation
- Worker startup/break-even
- PWA controlled/uncontrolled startup
- Vanilla JS, Solid, Svelte, and Rust framework comparisons

## Compatibility matrix

| Capability | Edge | Chrome | Firefox | Safari |
|---|---|---|---|---|
| WASM target | Executable installed, browser behavior untested | Executable installed, browser behavior untested | Not installed | Not probed |
| Static HTML | Not browser-tested | Not browser-tested | Not browser-tested | Not browser-tested |
| DOM bindings | Not browser-tested | Not browser-tested | Not browser-tested | Not browser-tested |
| Router | Not browser-tested | Not browser-tested | Not browser-tested | Not browser-tested |
| Worker | Not browser-tested | Not browser-tested | Not browser-tested | Not browser-tested |
| PWA/Service Worker | Not browser-tested | Not browser-tested | Not browser-tested | Not browser-tested |

## Accessibility

No accessibility or browser compatibility verdict is claimed. A later browser harness must test
semantic HTML, keyboard workflows, focus behavior, labels, and critical demo journeys.

## Regression thresholds

Only deterministic payload reporting is active. Timing thresholds must remain disabled until a
stable runner records distributions and hardware limits.

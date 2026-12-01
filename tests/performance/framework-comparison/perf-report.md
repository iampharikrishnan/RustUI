# FastUI vs vanilla JS — recorded result

Source: \perf-report.json\. Local single headless-Chromium run, 15 samples/workload, one Windows x64 machine. **Not a claim of superiority.**

| Metric | FastUI app | Vanilla JS app |
|---|---|---|
| Total payload (served bytes) | 123749 | 1700 |
| Startup p50 (ms, nav→interactive) | 57 | 46 |
| counterSet p50 (ms, sync) | 0.1 | 0.1 |
| labelUpdate p50 (ms, sync) | 0.1 | 0.1 |
| listReverse(100) p50 (ms, sync) | 0.5 | 0.3 |
| listInsert p50 (ms, sync) | 0.3 | 0.1 |
| listReverse mutations (p50) | 198 | 198 |
| other-workload mutations (p50) | 1 | 1 |

## Reading

- FastUI (wasm) app has **larger payload** and **slightly slower startup** (WASM download + init + glue).
- **Update latency is ~comparable**; keyed reverse is slightly more work in FastUI; **DOM mutation counts are equal**.
- This is a **small local synthetic comparison**, not proof FastUI is faster; not vs Solid/Svelte/Leptos; not stable-runner.

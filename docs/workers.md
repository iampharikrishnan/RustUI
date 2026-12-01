# Dedicated Workers

Worker support is opt-in through `fastui-worker`. It is not referenced by core runtime and does not
start automatically.

## Workload decision

Use a Worker only for an explicit workload that is too expensive for ordinary UI interaction.
Workers add startup, download, serialization, and cross-thread communication costs. Do not move
ordinary UI logic into a Worker.

## Lifecycle

```rust
use fastui_worker::browser::WorkerHandle;
use wasm_bindgen::JsValue;

let worker = WorkerHandle::spawn(
    "/worker.js",
    |event| println!("worker message: {:?}", event.data()),
    |event| eprintln!("worker error: {:?}", event.message()),
)?;

worker.post(&JsValue::from_str("work"))?;
worker.terminate();
# Ok::<(), fastui_worker::browser::WorkerError>(())
```

Dropping `WorkerHandle` removes native listeners and terminates the Worker.

## Transferable values

Use `post_with_transfer` for supported browser transfer objects:

```rust
let transfer = js_sys::Array::new();
worker.post_with_transfer(&JsValue::from_str("work"), &transfer)?;
# Ok::<(), fastui_worker::browser::WorkerError>(())
```

The application owns transfer-list construction and must use values supported by the browser. A
transferred object is detached from the sender and must not be reused.

## Messages and errors

`WorkerRequest` and `WorkerResult` provide an application-level request ID convention. They do not
serialize automatically and do not define a framework protocol.

## Break-even measurement

Measured locally in Chromium `158.0.8127.88` (see [phase15-report.json](./benchmarks/phase15-report.json)):

- **Worker spawn + initial round-trip:** `9.7 ms` median (`8.0 ms` min, `13.2 ms` p95).
- **1 KB, 0 compute iterations:** Main thread `0.0 ms` p50 vs Worker `0.1 ms` p50 (plus startup).
- **64 KB, 100k iterations:** Main thread `0.2 ms` p50 vs Worker clone `0.3 ms` / Transferable `0.2 ms` p50.
- **512 KB, 2M iterations:** Main thread `1.0 ms` p50 (p95 `24.6 ms`) vs Worker clone `2.1 ms` p50 / Transferable `1.2 ms` p50.
- **64 KB, 20M iterations:** Main thread `10.0 ms` p50 vs Worker Transferable `11.4 ms` p50 (offloads blocking compute from the UI thread).

Workers are only worthwhile when offloaded CPU work exceeds ~10 ms or would visibly block main-thread input/rendering; use `post_with_transfer` for large buffers.

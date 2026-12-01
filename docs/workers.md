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

No Worker startup or transfer benchmark has been run yet. Before enabling Worker guidance for an
application, measure:

- Worker download/creation time
- Worker script/WASM initialization
- Message serialization cost
- Transfer cost
- Main-thread workload cost
- Round-trip median/p95
- Memory

Workers are worthwhile only when measured workload savings exceed those costs.

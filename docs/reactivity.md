# FastUI Reactivity

## State and signals

Phase 4 provides a small fine-grained runtime:

```rust
use fastui_runtime::{Effect, signal};

let count = signal(0);
let count_for_effect = count.clone();

let effect = Effect::new(move || {
    println!("count: {}", count_for_effect.get());
});

count.set(1);
count.update(|value| *value += 1);
```

## API

- `signal(initial)` creates a typed signal handle.
- `Signal::get()` reads the current value and registers the current effect dependency.
- `Signal::set(value)` replaces the value and reruns dependent effects.
- `Signal::update(operation)` mutates the value and reruns dependent effects.
- `Effect::new(closure)` creates and immediately runs an effect.
- `Effect::dispose()` removes all dependencies and prevents stale reruns.

Effects rerun when a signal they read changes. Disposed effects are removed from the dependency
graph. Conditional reads are tracked again on each effect run, so dependencies no longer read are
removed.

## Scope

This runtime is synchronous and single-threaded. The only scheduler feature is `batch(operation)`,
which defers invalidated effects until the outermost batch completes and deduplicates each effect
within that cycle. There are no timers or broad task queues.

## Batch semantics

```rust
batch(|| {
    count.set(1);
    count.set(2);
});
```

- Multiple writes queue at most one rerun per effect.
- Nested batches remain open until the outermost batch completes.
- Flush order is the order effects were first invalidated.
- `dispose()` removes an effect even if queued for a batch.

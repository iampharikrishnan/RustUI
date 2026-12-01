# ADR 0002: Direct DOM and Fine-Grained Updates

## Status

Accepted for repository Phase 0.

## Context

Goals require real DOM updates, fine-grained bindings, no Virtual DOM, no runtime template parsing,
and low runtime overhead.

## Options

1. Use a third-party DOM/reactivity runtime.
2. Use thin `wasm-bindgen`/`web-sys` bindings and generated direct DOM operations.
3. Implement a custom DOM wrapper and scheduler.

## Recommendation

Start with thin standard bindings and generated direct operations. Add a scheduler only if
correctness or measurable update behavior requires it.

## Consequences

- The core remains responsible only for state/dependencies and minimal lifecycle.
- CSS, layout, events, and browser APIs remain browser-owned.
- Direct-DOM behavior must be proven with browser tests.

## Phase 6 scheduling decision

The measured runtime behavior justified an explicit `batch(operation)` API only. It prevents
duplicate effect runs when one operation writes multiple signals. It is synchronous, nested,
deduplicated, and does not install timers or a broad task queue.

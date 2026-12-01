# ADR 0005: Test Harness

## Status

Accepted for repository Phase 0.

## Decision

- Cargo unit and integration tests for Rust/compiler logic.
- `wasm-bindgen-test` for browser-executable WASM tests.
- Playwright for repeatable Edge/Chrome browser journeys once Node/browser tooling is added.
- Deterministic payload assertions and size reports in CI.
- Timing gates only on stable hardware; otherwise record distributions and trends.

## Consequences

Browser tooling is deliberately deferred from core runtime dependencies. It belongs in developer
and CI tooling, not application payloads.

# ADR 0005: Test Harness

## Status

Accepted for repository Phase 0.

## Decision

- Cargo unit and integration tests for Rust/compiler logic.
- Playwright for repeatable Chromium browser journeys; browser tests are part of the npm scripts and CI workflow.
- `wasm-bindgen-test` remains a candidate for exercising wasm-only Rust bindings directly; its browser test runner is not currently installed/configured.
- Deterministic payload assertions and size reports in CI.
- Timing gates only on stable hardware; otherwise record distributions and trends.

## Consequences

Browser tooling is deliberately deferred from core runtime dependencies. It belongs in developer
and CI tooling, not application payloads. Current Playwright API/router/Worker smoke tests exercise
native browser APIs; they do not prove that the wasm wrapper crates work end-to-end inside generated
applications.

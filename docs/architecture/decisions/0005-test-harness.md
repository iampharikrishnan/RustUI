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

## Update: wasm wrapper integration + cross-browser

`wasm-bindgen-cli` 0.2.130 is now installed in developer/CI tooling (not an application payload)
and a generated `wasm-bindgen` app (`tests/browser/apps/wasm-runtime`) exercises the
`fastui-runtime`, `fastui-browser`, `fastui-router`, and `fastui-worker` wasm wrappers end-to-end
in Playwright. Cross-browser smoke validation runs on Chromium, Firefox, and WebKit
(`scripts/test-cross-browser.js`). `wasm-bindgen-test` remains available but is not the primary
harness; Playwright drives the real generated app. Failed `cache.addAll` PWA install is covered.

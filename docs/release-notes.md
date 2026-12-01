# FastUI Prototype Release Notes

## Status

This repository is a prototype spanning Phases 0 through 16. It is not a stable framework release.

## Included

- Static HTML generation and build CLI.
- Parser/IR for the `.fastui` syntax.
- Fine-grained signals and effects.
- Direct DOM instruction generation and browser helpers.
- Component lifecycle handles.
- Explicit batching.
- Optional browser, routing, Worker and PWA crates.
- Development diagnostics.
- Deterministic payload reporting.
- Static-HTML-first SSR evaluation.

## Known limitations

- Runtime DOM activation is not complete.
- Browser integration tests are not automated.
- Worker browser behavior is not browser-tested.
- PWA lifecycle behavior is not browser-tested.
- Router browser behavior is not browser-tested.
- SSR/hydration is intentionally not implemented.
- No browser timing or framework comparison evidence exists.
- Accessibility and compatibility matrices are incomplete.
- Expressions are opaque parser text and are not type-checked.
- Text-list updates replace nodes rather than preserving keyed identity.

## Browser requirements

FastUI browser modules require a WASM-capable browser and native APIs. PWA/Worker features require
the browser support and secure-context rules documented in their guides.

## Verification

At minimum, verify:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
cargo check --workspace --target wasm32-unknown-unknown
cargo run -p fastui-cli -- build examples/hello-world
npm run benchmark
```

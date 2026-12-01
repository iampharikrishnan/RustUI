# Contributing

## Repository setup

FastUI is not a browser engine or a framework runtime-first project. Development follows
`IMPLEMENTATION_PLAN.md`; correctness and architectural constraints in `GOALS.md` take priority.

Prerequisites:

- Rust stable and rustfmt/clippy
- The `wasm32-unknown-unknown` Rust target
- A modern Chromium-based or Firefox browser for browser tests
- Node.js only for browser test tooling

Setup:

```powershell
rustup target add wasm32-unknown-unknown
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Release readiness checks

```powershell
cargo build --workspace --release
cargo check --workspace --target wasm32-unknown-unknown
cargo run -p fastui-cli -- build examples/hello-world
npm run benchmark
```

Implementation changes should include:

1. The applicable phase design and acceptance criteria.
2. Focused unit/compiler/browser tests.
3. Documentation updates for public behavior.
4. A dependency and complexity review.
5. Reproducible measurements when payload or performance is affected.

# Installation and Prerequisites

## What is FastUI?

FastUI is a Rust-to-WASM UI framework prototype built around three rules:

1. **Static HTML first**: build-time markup renders before WASM activates.
2. **Direct DOM updates**: no Virtual DOM, no runtime template parser, and no general DOM diffing.
3. **Opt-in modules**: routing, browser API wrappers, Web Workers, and PWA tooling are separate from the core.

## Prerequisites

- **Rust toolchain** (1.85+ with edition 2024; this workspace uses `stable-x86_64-pc-windows-gnu` on Windows)
- **WebAssembly target**: `wasm32-unknown-unknown`
- **A modern browser**: Chromium/Chrome or Microsoft Edge (Firefox/Safari not yet tested locally)
- **Node.js 24+** (only required for Playwright browser tests, size gzip/Brotli reports, and benchmark scripts)

Install the WASM target and verify the workspace:

```powershell
rustup target add wasm32-unknown-unknown
cargo fmt --all -- --check
cargo test --workspace
```

## Project structure

A minimal FastUI project created with `fastui new my-app` contains:

```text
my-app/
├── Cargo.toml        # cdylib crate with [workspace]
├── src/lib.rs        # WASM entry point (fastui_start)
├── index.html        # Contains <!--fastui-static--> insertion marker
├── app.fastui        # Markup parsed and rendered to static HTML at build time
└── app.js            # Minimal WASM loader and DOM activation
```

Optional files such as `fastui-pwa.json` are added only when you opt in to PWA tooling.

## Next step

Continue to [Create your first application](./begin-first-app.md) or follow the [10-minute beginner tutorial](./tutorial.md).

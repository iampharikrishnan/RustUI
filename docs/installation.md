# Installation and Prerequisites

## What is FastUI?

FastUI is a Rust-to-WASM UI framework prototype built around three rules:

1. **Static HTML first**: build-time markup renders before WASM activates.
2. **Direct DOM updates**: no Virtual DOM, no runtime template parser, and no general DOM diffing.
3. **Opt-in modules**: routing, browser API wrappers, Web Workers, and PWA tooling are separate from the core.

## Prerequisites

- **Rust stable toolchain** (1.85+ with edition 2024; `rust-toolchain.toml` selects the `stable` channel and lets rustup choose the host target)
- **WebAssembly target**: `wasm32-unknown-unknown`
- **A modern browser**: Chromium/Chrome or Microsoft Edge (Firefox/Safari not yet tested locally)
- **Node.js 24+** (only required for Playwright browser tests, size gzip/Brotli reports, and benchmark scripts)

Install the WASM target and verify the workspace:

```powershell
rustup target add wasm32-unknown-unknown
cargo fmt --all -- --check
cargo test --workspace
```

On Windows, the default stable host toolchain is MSVC and requires the Visual Studio C++ Build
Tools. If `link.exe` is unavailable and you use the GNU host toolchain, install it and select it
for the current PowerShell session:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --target wasm32-unknown-unknown --component rustfmt --component clippy
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
```

The repository toolchain file intentionally uses `channel = "stable"` and does not put a host
target triple in the channel value.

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

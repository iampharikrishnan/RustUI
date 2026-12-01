# Create and Run Your First FastUI Application

FastUI's first usable CLI path is Cargo-based. It intentionally does not include routing, PWA,
Workers, SSR, or browser framework runtimes by default.

## Create a project

From a FastUI checkout (the `fastui-cli` package is a workspace member), create a standalone app.
`fastui new` takes a single directory name and creates it in the current directory:

```powershell
cargo run -p fastui-cli -- new hello-world
```

A generated `hello-world/` contains `Cargo.toml` (a standalone `cdylib`, `[workspace]`),
`src/lib.rs`, `index.html`, `app.fastui`, and `app.js`.

## Build

```powershell
cargo run -p fastui-cli -- build hello-world
```

The build command produces `hello-world/dist/index.html`, `hello-world/dist/app.js`, and
`hello-world/dist/app.wasm`. Static HTML for proven-static markup is rendered before WASM
activation; there are no optional modules to fetch.

## Run locally

```powershell
cargo run -p fastui-cli -- dev hello-world
```

Open `http://127.0.0.1:4173`.

Static HTML is visible before WASM activation. If activation succeeds, the status changes from
"Rendered by static HTML." to "WASM activated." If activation fails, the page remains visible and
prints a clear browser-console error. `fastui dev` serves `dist/`, strips query strings, returns
404 for missing assets, and falls back to `index.html` for application routes.

## Optional wasm-bindgen pipeline

Apps that call the Rust `fastui-runtime` / `fastui-browser` / `fastui-router` / `fastui-worker`
wasm wrappers need the `wasm-bindgen-cli` tool to generate JS glue. See
[wasm runtime integration](wasm-runtime.md). The minimal `fastui new` app above does **not** need
it.

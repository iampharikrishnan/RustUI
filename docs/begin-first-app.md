# Create and Run Your First FastUI Application

FastUI's first usable CLI path is Cargo-based. It intentionally does not include routing, PWA,
Workers, SSR, or browser framework runtimes by default.

## Create a project

```powershell
cargo run -p fastui-cli -- new hello-world
cd hello-world
cargo run --manifest-path ..\Cargo.toml -p fastui-cli -- build
```

The build command produces `dist/index.html`, `dist/app.js`, and `dist/app.wasm`.

## Run locally

From the workspace root:

```powershell
cargo run -p fastui-cli -- dev examples/hello-world
```

Open `http://127.0.0.1:4173`.

Static HTML is visible before WASM activation. If activation succeeds, the status changes from
"Rendered by static HTML." to "WASM activated." If activation fails, the page remains visible and
prints a clear browser-console error.

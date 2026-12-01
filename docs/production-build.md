# Production Build

## Release build

```powershell
cargo run -p fastui-cli -- build examples/hello-world
```

The CLI builds with Cargo's release profile and copies:

- `index.html`
- `app.js`
- `app.wasm`

When `app.fastui` exists, the build parser generates static HTML and replaces
`<!--fastui-static-->` in `index.html`.

## Artifact size

```powershell
cargo run -p fastui-cli -- size examples/hello-world
npm run size
```

The Node report uses gzip level 9 and Brotli quality 11 from built-in zlib. Report browser, OS,
CPU, Node, Rust, profile, source commit, and build timestamp with every benchmark.

## Optional features

Routing, PWA, Workers, SSR, and browser diagnostics are not dependencies in the core workspace.
They must remain separate features and excluded from builds that do not reference them.

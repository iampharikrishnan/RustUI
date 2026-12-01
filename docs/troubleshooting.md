# Troubleshooting

## Rust toolchain & WASM target issues

- **Missing `wasm32-unknown-unknown` target:**
  Run `rustup target add wasm32-unknown-unknown`.
- **Wrong host toolchain on Windows (`link.exe` not found):**
  `rust-toolchain.toml` selects the `stable` channel; rustup chooses the host target. Install the
  Visual Studio C++ Build Tools for the default MSVC host, or install the GNU host toolchain and
  set `$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"` for your PowerShell session. Do not
  put a host triple such as `x86_64-pc-windows-gnu` in the toolchain `channel` value.

## Build and compile diagnostics

- **`index.html must contain <!--fastui-static-->`:**
  `fastui build` requires the `<!--fastui-static-->` marker inside `index.html` whenever `app.fastui` is present.
- **Parser error (`missing closing tag`, `attribute missing '='`, `unknown directive`):**
  FastUI attributes require `name="value"` or `name={expr}` (boolean HTML attributes like `disabled` must be written `prop:disabled={true}` or `disabled="true"`). Supported directives are `{#if ...}` and `{#for ... in ...}`.
- **Unsafe construct error (`prop:innerHTML`, `javascript:`, `<script>`):**
  Templates reject raw `<script>`, `<style>`, `prop:innerHTML`, and `javascript:` URLs by default. Put scripts in `app.js` and styles in standard CSS files.

## Browser console & WASM initialization failures

- **`WASM activation failed`:**
  Check that `dist/app.wasm` exists, is served with MIME type `application/wasm`, and that `app.js` imports match the WASM module exports.
- **Static content stays visible when WASM fails:**
  This is intentional progressive fallback (`GOALS.md` G1). Check DevTools Console and Network tab for the underlying fetch/instantiation error.

## Binding, event, and lifecycle cleanup issues

- **Effect stopped updating:**
  Verify the `Effect` handle was not dropped immediately (`let _ = Effect::new(...)` drops it right away! Bind it to a named variable `let _effect = ...` or pass it to `component.track_effect(...)`).
- **Event listener or observer keeps firing after unmount:**
  Store `EventBinding`, `Listener`, `PopStateListener`, or `ObserverHandle` inside a `Component` or call `drop()` / `.disconnect()` when tearing down.

## Route refresh & 404 issues

- **Nested route refresh (`/users/alice`) fails to load `/app.js` or `/app.wasm`:**
  Always reference `/app.js`, `/app.wasm`, `/manifest.webmanifest`, and `/pwa.js` with a leading `/` (root-relative), not `./`. Relative `./app.js` on `/users/alice` resolves to `/users/app.js` and returns `404`.
- **Static hosting on refresh:**
  Configure your static host to serve `index.html` for extensionless SPA routes while returning `404` for missing static asset extensions.

## PWA stale content, cache invalidation, and offline debugging

- **Service Worker does not register:**
  Verify `fastui-pwa.json` exists before running `fastui build`, and that you are serving over `https://`, `http://localhost`, or `http://127.0.0.1` (`window.isSecureContext === true`).
- **Stale content after redeploy:**
  `fastui build` hashes asset bytes into `CACHE_NAME = "fastui-v<hash>"`. The `activate` handler deletes older `fastui-*` caches, and `pwa.js` reloads once when `controllerchange` fires on update. In DevTools -> Application -> Service Workers, use **Update on reload** or **Unregister** while testing locally.
- **Debugging offline behavior:**
  Verify `navigator.serviceWorker.controller` is non-null before toggling Offline in DevTools or Playwright `context.setOffline(true)`.

## Browser support issues

- **Unsupported browser:**
  FastUI requires WebAssembly (`instantiateStreaming`), ES modules, and native DOM/History/Worker/ServiceWorker APIs. Chromium 158 is tested locally; Edge is installed but untested, Firefox was not found, and Safari was not probed.

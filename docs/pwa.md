# Optional PWA and Service Worker

PWA support is opt-in. Add `fastui-pwa.json` to a project:

```json
{
  "name": "My FastUI App",
  "short_name": "FastUI",
  "start_url": "./",
  "scope": "./",
  "display": "standalone",
  "theme_color": "#ffffff",
  "background_color": "#ffffff",
  "offline_fallback": "/index.html"
}
```

`fastui build` generates:

- `manifest.webmanifest`
- `asset-manifest.json`
- `sw.js`
- `pwa.js`

It also adds manifest and asynchronous registration links to `dist/index.html`.

## Cache policy

The generated worker:

- Pre-caches the application shell and known assets.
- Uses network-first navigation with an offline shell fallback.
- Uses cache-first for same-origin assets, then network fallback.
- Names caches `fastui-*`.
- Deletes stale FastUI caches during activation.

This is an application artifact, not a cache engine in the FastUI runtime.

## Secure context

Service Workers generally require HTTPS, `localhost`, or `127.0.0.1` (`window.isSecureContext`). FastUI registration skips insecure public hosts and remains off the initial UI critical path.

## Stale content and update policy

- `fastui build` hashes all cached asset bytes into `CACHE_NAME = "fastui-v<hash>"`.
- On update, `sw.js` installs the new cache, calls `self.skipWaiting()`, deletes older `fastui-*` caches during `activate`, and claims clients (`self.clients.claim()`).
- `pwa.js` tracks whether a controller was already active before registration (`hadController`); only subsequent updates reload the page once on `controllerchange` so first-time visitors do not experience an extra reload.
- Network-first navigation prevents stale HTML shells when online while falling back to the cached route or `offline_fallback` when offline.

## Disable PWA

Remove `fastui-pwa.json`. `fastui build` removes stale PWA artifacts and does not add manifest or registration output.

## Verified lifecycle tests

Verified in Chromium via `npm run test:pwa` (`tests/browser/pwa.spec.js`):

- Initial install, `navigator.serviceWorker.ready`, controller activation, and `fastui-v*` cache population
- Offline reload (`context.setOffline(true)`) serving cached shell and WASM
- Offline navigation to uncached routes falling back to `offline_fallback` (`/index.html`)
- Cache version update triggering automatic `controllerchange` reload and deleting stale `fastui-*` caches
- Failed `sw.js` registration not blocking static UI rendering or WASM activation
- Controlled repeat load median `81.118 ms` vs uncontrolled first load `129.255 ms` (`phase15-report.json`); the p95 distributions overlap, so this is not evidence that PWA control improves startup.

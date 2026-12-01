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

Service Workers generally require HTTPS or `localhost`. FastUI registration skips insecure public
hosts and remains off the initial UI critical path.

## Disable PWA

Remove `fastui-pwa.json`. `fastui build` removes stale PWA artifacts and does not add manifest or
registration output.

## Lifecycle and debugging

The browser controls install, activate, update, old-cache cleanup, and offline behavior. Test:

- Initial install
- Repeat load
- Offline navigation
- App-shell fallback
- Asset update
- Old-cache cleanup
- Failed cache install
- Controlled/uncontrolled startup

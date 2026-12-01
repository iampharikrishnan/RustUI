# Demo screenshots

Current rendered output captured in headless Chromium by `node scripts/screenshots.js`
(regenerated; screenshots are verified against real rendered output, not hand-drawn).

| Demo | Screenshot |
|---|---|
| Hello world (static HTML + WASM activation) | ![Hello world](screenshots/hello-world.png) |
| Generated wasm-runtime app (reactive bindings, class, style, keyed list) | ![wasm-runtime](screenshots/wasm-runtime.png) |

Regenerate:

```sh
npm run screenshots
```

Related: [tutorial](tutorial.md), [initial rendering](initial-rendering.md).

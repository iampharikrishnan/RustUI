# Critical demo workflow review

Review date: 2026-12-02. This is a **documented review**, not a claim of human manual sign-off.
Each critical workflow was **run** in headless Chromium (and, where noted, Firefox/WebKit/Edge via
`npm run test:cross-browser`), and findings recorded. Automated coverage is cited; the
`TEST_PLAN.md` "Manual review of critical demo workflows" item remains open for human sign-off.

## Workflows reviewed

| Workflow | How verified | Result |
|---|---|---|
| Static HTML visible before WASM activation | `npm run test:browser` (`hello-world.spec.js`) | Pass; `h1` identity preserved. |
| WASM activation failure leaves static content | `test:browser` abort `app.wasm` | Pass; clear error, content stays. |
| Counter reactive update | `test:wasm-runtime`, `examples/counter`, perf app | Pass. |
| Class + style updates | `test:wasm-runtime`, `test:cross-browser` | Pass. |
| Keyed list insert/remove/reorder + identity | `test:wasm-runtime`, `test:cross-browser`, `test:performance` | Pass. |
| Conditional rendering | `test:wasm-runtime` | Pass. |
| Forms + native validation | `npm run test:forms` | Pass (browser-owned). |
| Router navigation/back/refresh + wasm wrapper | `npm run test:router`, `test:wasm-runtime`, `test:cross-browser` | Pass. |
| Worker message/error/termination + wasm wrapper | `npm run test:worker`, `test:wasm-runtime`, `test:cross-browser` | Pass. |
| Browser APIs (fetch/storage/timer/observer/event) + wasm wrappers | `npm run test:browser-apis`, `test:wasm-runtime` | Pass. |
| PWA install/offline/update/stale-cache/blocked/failed-cache | `npm run test:pwa` | Pass. |
| Accessibility smoke (semantic, keyboard, labels, ARIA, reduced-motion) | `npm run test:a11y` | Pass (not full axe/human). |

## Findings / fixes

- `docs/begin-first-app.md` had confusing `fastui new` + `cd` + `cargo run --manifest-path` steps;
  rewritten to match actual CLI output. (Beginner-clarity fix.)
- No unsafe raw-HTML escape hatch exists; unsafe `innerHTML`/`outerHTML` are rejected; documented.
- Minimal `fastui new` app does not require `wasm-bindgen`; optional wasm-runtime pipeline documented
  (`docs/wasm-runtime.md`).
- `TextListBinding` replaces nodes (documented); `KeyedListBinding` preserves identity.
- Cross-browser smoke passes Chromium/Firefox/WebKit/Chrome/Edge; Safari itself unavailable.

## Remaining

- Human manual review + sign-off (this doc is automated + documented, not human).
- Full a11y audit (axe) + manual screen-reader pass.
- Hardware/OS matrix beyond local Windows Chromium/Edge/Firefox/WebKit.

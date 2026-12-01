# SSR and Hydration Evaluation

## Decision

FastUI is currently static-HTML-first. Full server-side rendering and hydration are deferred until
a concrete use case proves they are necessary.

## Why

The current initial rendering path:

- Generates static HTML at build time.
- Shows that HTML before WASM activation.
- Leaves dynamic expressions and regions for later runtime activation.
- Requires no server runtime.
- Fits static hosting, PWA shells, and the browser-owned cache model.

Full SSR would add an application server, server/client state serialization, hydration identity,
mismatch recovery, and deployment complexity. The current architecture and repository scope do not
justify those costs.

## Future prototype conditions

Add SSR only when the team can demonstrate:

- A target workload whose dynamic server-first output matters.
- A small server/client state boundary.
- Stable activation or hydration metadata.
- Mismatch detection and recovery.
- Payload and startup measurements that justify the capability.

## Static HTML use

Use `app.fastui` and `<!--fastui-static-->` for build-time HTML. Do not expect dynamic expressions,
properties, events, conditionals, lists, or components to execute during static generation.

Future SSR documentation must keep stable features separate from experimental behavior and must
not document hypothetical APIs.

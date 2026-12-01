# ADR 0006: SSR and Hydration

## Status

Accepted: defer full SSR/hydration. Continue with static HTML plus client activation.

## Context

FastUI has:

- A build-time/static HTML path.
- Static content that can appear before WASM initialization.
- Fine-grained Rust state and direct-DOM primitives.
- No server runtime or application server contract.
- No browser hydration identity system.
- Optional PWA, routing, Worker, and browser modules.

Full SSR or hydration would require:

- A server-side Rust DOM/HTML execution model.
- Server/client state serialization or a shared state contract.
- DOM node identity and activation metadata.
- Mismatch detection and recovery behavior.
- Server bundling/deployment integration.
- Additional test, payload, startup, and cache complexity.

## Options

### 1. Static HTML only

Generate static subtrees at build time and activate dynamic behavior in the browser.

Advantages:

- Minimal runtime and server requirements.
- Content is visible before WASM.
- No server/client state divergence for static content.
- Fits browser-native caching and PWA behavior.

Cost:

- Dynamic expressions, lists, conditionals, and server-loaded state are not rendered before WASM.

### 2. Full SSR plus hydration

Render application markup on a server and activate existing DOM on the browser.

Advantages:

- Dynamic server-side first paint.
- Potential SEO and social-preview benefits for server-rendered applications.

Cost:

- Significant framework/server infrastructure.
- Mismatch and state consistency problems.
- Two execution environments for application code.
- Additional payload, startup, deployment and diagnostic burden.

### 3. Server HTML plus no hydration

Render server HTML and allow the browser to mount a separate client application.

Advantages:

- Simple conceptual separation.

Cost:

- Static nodes may be reconstructed or duplicated.
- Server HTML is not activated rather than hydrated.
- It does not satisfy the no-unnecessary-DOM-reconstruction constraint.

## Decision

Defer full SSR/hydration. Keep static HTML and progressive activation as the Phase 13 default.

An SSR capability should be considered only if all of the following are true:

1. A representative workload requires dynamic server-first content.
2. Static HTML cannot meet the measured SEO/accessibility/loading requirement.
3. Server/client state can be represented with a small explicit boundary.
4. A prototype demonstrates mismatch detection and recovery.
5. Payload and startup measurements justify the added complexity.

## Activation contract

Static nodes must remain visible and must not be reconstructed during activation.
Dynamic behavior may activate existing nodes or add only binding regions that correspond to compiler
metadata. Hydration mismatch handling is a future prototype concern, not a core guarantee today.

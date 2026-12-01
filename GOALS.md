# FastUI — Goals, Vision, and Constraints

## 1. Vision

FastUI is a lightweight, compiler-oriented UI framework written primarily in Rust and targeting the browser through WebAssembly (WASM). It aims to make web applications feel fast and responsive while remaining easy to learn, use, debug, and maintain.

FastUI should combine:
- Fast initial loading and progressive rendering.
- Smooth interactions and efficient updates.
- A minimal runtime and dependency footprint.
- A familiar, approachable developer experience.
- Compiler-driven optimization.
- Real DOM updates without a Virtual DOM.
- Browser-native facilities instead of recreating browser infrastructure.
- Optional capabilities that do not burden applications that do not use them.

**Core principle:** FastUI should optimize what the browser does not already optimize for us. It should compile application logic into a small execution model, update the real DOM efficiently, and leave CSS, layout, paint, compositing, GPU, networking infrastructure, and browser cache behavior to the browser.

## 2. Goals

### G1 — Fast initial display
- Permit static HTML to render before WASM initialization whenever feasible.
- Keep bootstrap code and core runtime small.
- Avoid unnecessary startup work.
- Minimize WASM imports, initialization work, allocations, and dependencies.
- Explore streaming compilation/loading and generated loading hints where appropriate.
- Do not require framework activation for static content to appear.

### G2 — Efficient reactive updates
- Fine-grained state-to-DOM updates.
- No Virtual DOM.
- No general-purpose runtime DOM diffing.
- Avoid runtime template parsing.
- Avoid unnecessary DOM mutations, traversal, allocations, and reads.
- Avoid layout thrashing.
- Batch compatible updates only when justified by correctness and measured performance.

### G3 — Lightweight by construction
- Feature modules are opt-in or eliminated at build time.
- Unused features must not affect shipped application size.
- Avoid large runtime component trees, universal schedulers, networking engines, caching engines, and framework-internal infrastructure that duplicates browser features.
- Minimize third-party dependencies and audit dependency necessity.
- Provide size measurements for every significant addition.

### G4 — Learnable and ergonomic
- Basic HTML/CSS and Rust knowledge should be enough to start.
- Simple tasks should have simple APIs and examples.
- Prefer familiar, readable syntax and Rust conventions.
- Provide sensible defaults and a short path from project creation to running app.
- Hide compiler/runtime complexity unless the developer needs it.
- Avoid competing abstractions for the same job.
- Make error messages understandable and actionable.

### G5 — Progressive capabilities
The core should remain small. Optional features may include:
- SPA routing.
- PWA tooling / Service Worker generation and registration.
- Dedicated Worker helpers.
- Browser API ergonomics.
- SSR and hydration, if proven feasible and valuable.
- Development-only diagnostics and DevTools.

### G6 — Use the browser appropriately
FastUI must not reimplement:
- CSS parsing or styling.
- Layout.
- Paint or compositing.
- GPU rendering for normal UI.
- HTTP cache.
- Browser history.
- Fetch/network infrastructure.
- A general browser storage engine.
- Native DOM event infrastructure.

Use standard DOM, CSS, Fetch, History, Storage, Workers, Cache API, Service Worker, and other browser APIs through thin bindings or generated code.

### G7 — Optional PWA support
PWA support is optional and must not affect non-PWA applications.
PWA tooling may generate/configure:
- Web app manifest integration.
- Service Worker.
- Asset manifest.
- Cache versioning and cleanup.
- Offline shell/fallback.
- Application-specific request handling.
- Optional background sync or push integration, subject to browser support.

Service Worker code must not block initial UI rendering or WASM activation. Avoid building a framework cache engine or complex automatic caching policy. Prefer generated, application-specific code and browser-native APIs.

### G8 — No unnecessary worker overhead
Dedicated Workers are optional. Do not automatically move ordinary UI logic into Workers. Provide thin integration only for explicitly offloaded workloads. Workers must not delay startup or add dependencies when unused.

### G9 — Evidence-based performance
FastUI must not claim Rust/WASM is automatically faster than JavaScript.
Benchmark against appropriate baselines and frameworks, including:
- Vanilla JS.
- Solid.
- Svelte.
- Leptos or other relevant Rust frameworks, where feasible.

Benchmarks must disclose versions, devices, browsers, workloads, methodology, build settings, and limitations.

## 3. Non-goals

FastUI is not:
- A browser engine.
- A CSS/layout engine.
- A Canvas-first UI framework.
- A GPU renderer.
- A Virtual DOM framework.
- A mandatory PWA framework.
- A background job system.
- A networking or cache management platform.
- A framework that requires every application to use routing, workers, SSR, or PWA features.

## 4. Architecture

### Build-time
- Parser / syntax front-end.
- Intermediate representation (IR), if it materially helps.
- Static and dependency analysis.
- Reactive binding analysis.
- Direct DOM code generation.
- Optimizations and dead-code elimination.
- Bundle / artifact generation.
- Optional loading optimization and PWA artifact generation.

### Browser critical path
- Minimal bootstrap.
- Minimal reactive runtime.
- State/signals.
- Dependency tracking (runtime or compile-time-assisted, based on implementation evidence).
- Minimal scheduler.
- Direct DOM binding operations.
- Event binding.
- Lifecycle/cleanup.

### Optional modules
- Router.
- Thin browser API bindings.
- Dedicated Worker integration.
- PWA/Service Worker tooling.
- SSR/hydration.
- Dev-only diagnostics.

### Browser-owned
- CSS.
- Style calculation.
- Layout.
- Paint.
- Compositing and GPU.
- HTTP cache and network scheduling.
- History infrastructure.
- Native event system.
- Browser storage APIs.

## 5. Architecture constraints

1. Do not introduce a Virtual DOM.
2. Do not require a runtime component tree for ordinary updates.
3. Do not parse UI templates at runtime.
4. Do not require WASM to display static content.
5. Do not make Service Workers or Workers mandatory.
6. Do not create custom GPU rendering or CSS/layout engines.
7. Do not duplicate browser caching, history, network, or rendering systems.
8. Do not add feature code to core unless it is demonstrably necessary.
9. Do not sacrifice developer ergonomics for theoretical performance.
10. Do not make performance claims without reproducible measurements.
11. Prefer compile-time work over runtime work when it is practical, understandable, and maintainable.
12. Prefer standard HTML, CSS, Rust, and browser API concepts.

## 6. Provisional performance targets

These are hypotheses and goals, not guarantees. Establish a baseline and revise based on measurements.

- Minimal application WASM: target at or below 10 KB gzip, where feasible.
- Minimal complete application payload: target at or below 15 KB gzip, where feasible, excluding application assets and CSS that are separately reported.
- Core runtime initialization: aim for less than 10 ms on a defined reference device, excluding download and compilation; benchmark and disclose methodology.
- Simple reactive update: aim for less than 1 ms on a defined reference device where feasible.
- No unrelated DOM updates for a simple state change.
- Keep startup allocations and runtime dependencies minimal.

Report raw, gzip, and Brotli sizes when applicable. Separate framework code from application code. Include WASM download, compilation, initialization, first display, interaction, memory, and update metrics.

## 7. Success criteria

FastUI is considered a viable prototype only when:
- A beginner can create and run a project using documented commands.
- A simple UI works without a Virtual DOM.
- Static content is visible before runtime activation, where the architecture supports it.
- Reactive updates affect only required DOM nodes.
- Core tests and browser tests pass.
- Feature opt-in works and unused modules are excluded.
- PWA features are optional and don't block rendering.
- Performance comparisons are reproducible and honest.
- Documentation covers the beginner path and common application patterns.
- The framework can be maintained without disproportionate complexity.

## 8. Decision policy

Before adding a feature, ask:
1. Does it materially improve performance, safety, developer experience, or maintainability?
2. Does the browser or Rust ecosystem already provide it?
3. Can it be handled at compile time?
4. Can it be an optional module?
5. What is the cost in code size, complexity, maintenance, and startup?
6. How will it be tested and measured?
7. Can the developer-facing API remain intuitive?

Reject or defer features whose value does not justify their complexity.

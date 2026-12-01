# FastUI — Test and Validation Plan

## 1. Testing philosophy

FastUI must validate correctness, simplicity, small footprint, browser compatibility, and performance. Tests should be layered. Avoid flaky timing tests and artificial benchmarks. Test observable behavior and generated artifacts.

Every implementation phase in `IMPLEMENTATION_PLAN.md` should have tests and acceptance criteria. A failing test must not be hidden, skipped without explanation, or reported as passing.

## 2. Test layers

### A. Unit tests
Test isolated compiler/runtime primitives:
- Parsing.
- IR transformations.
- Static analysis.
- Dependency analysis.
- Code generation helpers.
- State/signals.
- Scheduler.
- Lifecycle cleanup.
- Attribute/property handling.
- Event binding logic.

### B. Compiler tests
Use fixture inputs and expected outputs or snapshots, with snapshots reviewed rather than blindly accepted:
- Valid syntax.
- Invalid syntax and diagnostic messages.
- Static subtree output.
- Reactive bindings.
- Event bindings.
- Conditional nodes.
- Lists.
- Components.
- Optional feature inclusion/exclusion.
- Dead-code elimination.
- Optimization transformations.

### C. Browser integration tests
Use real browsers and a repeatable harness:
- DOM creation.
- Binding activation.
- Reactive updates.
- Event handlers.
- Form interaction.
- Conditional DOM.
- List updates.
- Lifecycle disposal.
- Navigation if router exists.
- Browser API bindings.
- Static content before activation.
- WASM initialization behavior.

### D. End-to-end tests
Test representative user journeys in generated applications:
- Start project and render.
- Interact with UI.
- Navigate.
- Load data.
- Handle errors.
- Refresh routes.
- PWA offline journey if enabled.

### E. Performance tests
Measure and compare:
- HTML/CSS/WASM/JS payload sizes.
- Raw, gzip and Brotli size.
- WASM download.
- WASM compilation.
- Runtime initialization.
- First visible content.
- First interactive behavior.
- Reactive update latency.
- DOM mutation count.
- Memory.
- CPU time.
- Navigation.
- Worker overhead and break-even point.
- Service Worker controlled/uncontrolled startup impact.

### F. Compatibility tests
Maintain a browser/version matrix and validate:
- Supported APIs.
- WASM features.
- DOM behavior.
- Router behavior.
- Service Worker behavior.
- Worker behavior.
- PWA installation-related behavior where testable.
- Accessibility.

## 3. Compiler tests

### Parser
- [x] Basic markup.
- [x] Nested markup.
- [x] Text and expressions.
- [x] Attributes and properties.
- [x] Events.
- [x] Conditional syntax.
- [x] Iteration syntax.
- [x] Components.
- [x] Malformed markup.
- [x] Invalid expression.
- [x] Unknown directive.
- [x] Useful source location in diagnostics.

### Static analysis
- [x] Identify static nodes.
- [x] Identify dynamic bindings.
- [x] Dependency mapping from supported expression text.
- [x] Detect unused `{#for}` bindings and dead branches.
- [x] Optional feature usage.
- [x] Unsupported/unsafe construct diagnostics.
- [x] Analysis correctness after transformation.

### Code generation
- [x] Static DOM generation.
- [x] Text bindings.
- [x] Attribute/property bindings.
- [x] Class/style updates.
- [x] Events.
- [x] Conditional insertion/removal.
- [x] List updates.
- [x] Cleanup.
- [x] Optional code paths.
- [x] Generated output compiles.

### Optimization
- [x] Simple literal folding (string, boolean, integer).
- [x] `{#if false}` elimination and `{#if true}` unwrapping.
- [x] Static hoisting, if implemented.
- [x] Specialization.
- [x] Optimization doesn't change observable semantics.
- [x] Unused optional modules excluded. *(minimal app has no optional deps/artifacts; `cargo tree` empty; browser test.)*
- [x] Production and development diagnostics output differs as intended (`fastui inspect` in debug and release).

## 4. Reactive runtime tests

- [x] Signal initialization and read.
- [x] Signal write.
- [x] Multiple dependents.
- [x] No update for unrelated binding.
- [x] Multiple writes in same cycle.
- [x] Derived expression.
- [x] Conditional dependency changes.
- [x] Repeated/list dependencies.
- [x] Disposal removes dependencies.
- [x] No stale updates after disposal.
- [x] Error propagation through derived values/effects.
- [x] Reentrancy behavior.
- [x] Ordering guarantees.
- [x] Scheduler behavior (if present).
- [x] No duplicate updates where batching is promised.
- [x] Memory/lifecycle tests for repeated mount/unmount (subscription/effect-owner counts).

## 5. DOM tests

- [x] Create and insert nodes.
- [x] Text update.
- [x] Attribute update.
- [x] Property update.
- [x] Class update. *(`bind_class`, browser test.)*
- [x] Style update. *(`bind_style`, browser test.)*
- [x] Event binding.
- [x] Event removal.
- [x] Conditional rendering.
- [x] List insertion through `KeyedListBinding` in a browser. *(node identity verified.)*
- [x] List removal through `KeyedListBinding` in a browser. *(node identity verified.)*
- [x] List reorder through `KeyedListBinding` in a browser. *(node identity verified.)*
- [x] Keyed diff planning for insertion/removal/reorder is unit-tested; DOM node identity remains browser-unverified.
- [x] Cleanup after component/region disposal.
- [x] No unnecessary mutation for unrelated state.
- [x] No unsafe HTML injection by default (static HTML escaping and unsafe `innerHTML`/`outerHTML` diagnostics).
- [ ] Explicit unsafe escape hatch, if supported, is documented and tested.

## 6. Initial loading tests

- [x] Static HTML appears before WASM activation in supported scenarios.
- [x] WASM failure does not blank already-rendered static content.
- [x] Bootstrap handles failure clearly.
- [x] Bootstrap does not load optional modules.
- [x] Minimal hello-world load through WASM activation is measured locally (not split into download/compile/init).
- [x] Static `h1` node identity is preserved across activation.
- [x] Loading hints are appropriate and not excessive. *(no excessive hints; static content intact; test.)*
- [x] Static content remains visible after WASM activation failure.

## 7. Browser API tests

- Browser smoke tests exercise native APIs; the wasm wrappers are compiled but are not yet driven by the generated hello-world app.
- [x] Native Fetch success/error/abort behavior in Chromium.
- [x] Fetch success/error/abort through `fastui-browser` wasm wrappers. *(generated app; `npm run test:wasm-runtime`.)*
- [x] Storage success/failure.
- [x] Timer lifecycle.
- [x] Native Observer disconnect and native Event cleanup smoke checks.
- [x] Observer/Event cleanup through `fastui-browser` wrappers. *(`events::Listener` drop + `events::observers::mutation` disconnect; test.)*
- [x] API wrappers do not unnecessarily duplicate native behavior.

## 8. Router tests (optional module)

- [x] Matching static routes.
- [x] Parameter routes.
- [x] Unknown route.
- [x] Navigation.
- [x] Back/forward.
- [x] URL query/hash.
- [x] Native PopState listener cleanup smoke check.
- [x] Refresh at a nested route preserves static shell/WASM activation.
- [x] Lazy route loading if supported.
- [x] Lazy route pending/loaded/failed states (Rust unit tests).
- [x] Router is excluded from builds without routing.

## 9. Worker tests (optional)

- [x] Worker creation only when explicitly used.
- [x] Message transfer.
- [x] Error handling.
- [x] Termination/cleanup.
- [x] Caller-owned synchronous fallback when `Worker` is unavailable; the optional Worker crate does not provide automatic fallback.
- [x] No worker startup on simple app.
- [x] Worker startup and payload/compute overhead measured locally in Chromium.
- [x] Worker does not block main UI (Chromium responsiveness smoke check).
- [x] Worker API limitations documented.

## 10. PWA / Service Worker tests (optional)

- [x] PWA disabled: no SW artifacts or registration.
- [x] PWA enabled: generated artifacts valid.
- [x] SW registration is non-blocking.
- [x] First install lifecycle and active controller (Chromium).
- [x] Cache installation and shell asset population (Chromium).
- [x] Cache versioning.
- [x] Old cache cleanup.
- [x] Offline app shell.
- [x] Offline cached asset behavior (shell and WASM).
- [x] Offline navigation fallback.
- [x] Network-first navigation and same-origin asset policy (generated-worker assertions plus browser lifecycle).
- [x] Stale content policy documented.
- [x] Update lifecycle and stale cache cleanup.
- [x] Failed cache installation behavior (blocked registration is tested; failed `cache.addAll` install fails, no active worker, no populated cache, online rendering works).
- [x] Service Worker does not block online static rendering or WASM activation.
- [ ] Push/background sync behavior only tested where supported and explicitly enabled.
- [x] Secure-context and browser requirements documented.
- [x] No cache-management engine is included in core runtime.
- [x] Controlled vs uncontrolled first-load timing recorded locally (not a stable-runner result).

## 11. SSR/hydration tests (only if implemented)

- [ ] Server output.
- [ ] Client activation.
- [ ] Matching server/client output.
- [ ] Mismatch detection.
- [ ] Mismatch recovery.
- [ ] Event activation.
- [ ] State consistency.
- [ ] Error handling.
- [ ] Payload and performance impact.
- [ ] SSR module remains optional.

## 12. Accessibility tests

- [x] Semantic HTML smoke check.
- [x] Keyboard interaction and focus behavior.
- [x] Labels and form controls.
- [x] ARIA live-region update smoke check.
- [x] Reduced-motion preference check and CSS guidance.
- [x] Automated Chromium accessibility smoke checks on semantic HTML, keyboard/focus, labels, and live regions.
- [ ] Manual review of critical demo workflows.

## 13. Performance methodology

Create fixed benchmark fixtures and publish:
- Browser and version.
- OS.
- Device/CPU.
- Memory.
- Build settings.
- Framework version/commit.
- Dependency versions.
- Workload and dataset.
- Warm/cold conditions.
- Measurement technique.
- Sample count.
- Median and distribution, not just best run.
- Known limitations.

### Workloads
1. Minimal hello-world.
2. Static large page.
3. Counter.
4. Form with multiple bindings.
5. Conditional regions.
6. Large list initial render.
7. List update and reorder.
8. Many independent signals.
9. Frequent update workload.
10. Navigation.
11. API-driven data update.
12. PWA first load and repeat load.
13. Worker workload (with and without offloading).

### Metrics
- Initial HTML display.
- WASM bytes.
- WASM compile time.
- Bootstrap initialization.
- Time to interaction.
- Update latency.
- DOM mutations.
- CPU time.
- Memory.
- Bundle size.
- Worker overhead.
- PWA request/activation impact.

### Comparisons
Use Vanilla JS, Solid, Svelte, and selected Rust frameworks where feasible. Keep workload and semantics as similar as possible. Do not use incomparable settings or cherry-pick results.

## 14. Regression thresholds

Thresholds should be set after baseline measurements. Initially:
- Record all metrics.
- Flag large changes for review.
- Avoid flaky CI timing gates on shared runners.
- Gate deterministic payload size and correctness where practical.
- Establish hardware-specific performance gates only on stable runners.
- Track trend lines.

## 15. CI expectations

- [x] Formatting.
- [x] Lint.
- [x] Unit tests.
- [x] Compiler tests.
- [x] Build examples.
- [x] Browser tests.
- [x] WASM build.
- [x] Dependency audit.
- [x] Size report.
- [ ] Performance benchmark report on stable runner, if available.
- [x] Documentation examples validated.
- [x] PWA tests for optional module.
- [x] No unverified test claims.

## 16. Acceptance criteria for a prototype

- [x] A clean checkout can build.
- [x] Beginner example runs.
- [x] Static markup is available before runtime activation where designed.
- [x] Reactive state changes update only required DOM.
- [x] No VDOM or generic diffing exists.
- [x] Unused optional modules are excluded.
- [x] Core runtime is measured and size-reported.
- [x] All core test layers pass.
- [x] PWA support is opt-in and tested.
- [x] Performance report is reproducible.
- [x] Known limitations are published.


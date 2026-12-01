# FastUI — Step-by-Step Implementation Plan

## Instructions for the implementation agent

Implement FastUI incrementally, using this document as the roadmap and `GOALS.md` as the architectural authority. Use `TEST_PLAN.md` as acceptance and verification guidance and `DEVELOPER_DOCS_PLAN.md` as the documentation roadmap.

**Do not attempt to implement every phase in one enormous change.** Work phase-by-phase, make each phase buildable and testable, and update the progress checklist and decision log. Before substantial code, inspect the repository, available toolchain, browser target, Rust/WASM ecosystem, and existing relevant projects. Research current APIs and limitations where necessary; record sources and decisions in `docs/architecture/decisions/`. Avoid blindly copying code from other projects.

For each phase:
1. Inspect relevant existing code and research.
2. Write a short phase design and acceptance criteria.
3. Implement the smallest useful scope.
4. Run tests, linting, and relevant benchmarks.
5. Fix regressions.
6. Update docs and progress.
7. Commit-ready review: dependency audit, complexity review, code-size review.
8. Mark checklist items only when verified.

Do not invent test results or mark work complete without running the applicable commands.

## Phase 0 — Repository and ecosystem reconnaissance

- [x] Inspect repository and environment.
- [x] Identify Rust toolchain, WASM targets, build tools, browser test options, and CI environment.
- [x] Research direct-DOM/fine-grained Rust/WASM frameworks and compiler-oriented frameworks.
- [x] Study relevant patterns in Leptos, Dominator, Sycamore, Fusor, Silkenweb, Solid, and Svelte, without assuming any framework is deficient.
- [x] Evaluate existing Rust crates for DOM, WASM bindings, parsing, testing, and bundling.
- [x] Define initial benchmark environment and baselines.
- [x] Document API/syntax options and major tradeoffs.
- [x] Create decision records for architecture, language, syntax, dependency choices, and build pipeline.
- [x] Establish project directory structure and contribution workflow.

Deliverables: research notes, architecture decision records, initial repository scaffold, reproducible baseline methodology.

## Phase 1 — Developer experience and project skeleton

- [x] Define the intended FastUI syntax using small examples and a syntax specification.
- [x] Define project creation, dev, build, test, and check commands.
- [x] Implement CLI scaffolding if a CLI is selected.
- [x] Create a minimal application template.
- [x] Establish error handling and diagnostics conventions.
- [x] Establish code formatting, linting, and CI.
- [x] Ensure the default project does not include optional modules.
- [x] Validate the beginner flow from empty directory to running page.

Deliverables: working skeleton, hello-world application, CLI or documented build path, initial docs.

## Phase 2 — Compiler front-end

- [x] Implement markup/parser front-end for the chosen syntax.
- [x] Define a stable internal representation only as complex as necessary.
- [x] Support static nodes and text.
- [x] Support expressions and bindings.
- [x] Support events.
- [x] Support attributes and properties.
- [x] Support component boundaries/composition if in syntax scope.
- [x] Produce clear compile errors with location and context.
- [x] Test malformed and edge-case input.
- [x] Keep parser/runtime concerns separated.

Deliverables: parser, IR (if justified), parser diagnostics, parser tests, syntax docs.

## Phase 3 — Static HTML and initial rendering path

- [x] Generate static markup where possible.
- [x] Define the relationship between generated HTML and runtime activation.
- [x] Ensure static content is usable before WASM activation.
- [x] Avoid unnecessary DOM reconstruction during activation.
- [x] Define activation/hydration strategy for the prototype, even if full SSR/hydration is deferred.
- [x] Test initial content, attributes, and activation behavior.
- [x] Investigate browser-native resource hints and avoid excessive hints.

Deliverables: static output path, initial render demo, activation strategy, tests.

## Phase 4 — Core reactive primitives

- [x] Design the smallest state/signal API.
- [x] Implement state storage and read/write operations.
- [x] Implement dependency registration and invalidation.
- [x] Determine which dependency work can be done compile-time versus runtime.
- [x] Implement cleanup/disposal semantics.
- [x] Define behavior for nested, repeated, and dynamically conditional dependencies.
- [x] Test consistency, cycles/invalid dependency patterns, cleanup, and memory safety.
- [x] Avoid adding a broad reactive abstraction ecosystem.

Deliverables: core state/reactivity, API examples, unit tests.

## Phase 5 — Direct DOM bindings

- [x] Generate direct DOM creation operations.
- [x] Bind text expressions to text nodes.
- [x] Bind attributes and properties.
- [x] Bind class/style expressions using appropriate native APIs.
- [x] Bind events.
- [x] Support conditional DOM.
- [x] Support iteration/list updates with a minimal implementation.
- [x] Handle node ownership and lifecycle cleanup.
- [x] Avoid virtual DOM, general diffing, and runtime template interpretation.
- [x] Benchmark DOM update scenarios. *(Chromium DOM mutation fixture added)*

Deliverables: direct DOM engine, compiler integration, browser tests, update benchmarks.

## Phase 6 — Minimal scheduler and batching

- [x] Establish whether scheduling is necessary for initial primitives.
- [x] Implement a minimal scheduler only for demonstrated use cases.
- [x] Prevent duplicate binding updates within a scheduling cycle.
- [x] Ensure ordering and consistency.
- [x] Avoid broad task scheduling or background scheduling features.
- [x] Test synchronous/asynchronous state changes and batching semantics.
- [x] Benchmark Rust batching versus direct effect updates. *(25 release samples per workload; `npm run benchmark`)*
- [x] Benchmark browser-side batching versus direct FastUI runtime updates. *(Generated wasm-runtime app in Chromium; `npm run benchmark:runtime`; `docs/benchmarks/runtime-batching.json`.)*

Deliverables: minimal scheduler if justified, deterministic tests, benchmarks.

## Phase 7 — Component composition and common UI patterns

- [x] Define component API and lifecycle.
- [x] Ensure component abstraction does not introduce mandatory runtime tree overhead.
- [x] Implement reusable component composition.
- [x] Define property/attribute and event passing.
- [x] Support children/slots only if they fit the design.
- [x] Implement forms and common patterns through native elements.
- [x] Test component lifecycle, reuse, nesting, and cleanup.
- [x] Provide examples.

Deliverables: composition model, component examples, lifecycle tests.

## Phase 8 — Build pipeline and optimization

- [x] Establish production build pipeline.
- [x] Optimize WASM and application artifacts.
- [x] Support dead-code elimination and optional features.
- [x] Measure raw/gzip/Brotli sizes.
- [x] Verify static subtree hoisting is not applied unless the IR proves a node static.
- [x] Verify constant expressions are not speculated; static attributes/text use the existing static HTML path.
- [x] Avoid optimization passes whose costs outweigh gains.
- [x] Add reproducible size reporting.
- [x] Document optimization modes.

Deliverables: production build, size report, optimization tests, benchmark artifacts.

## Phase 9 — Browser API ergonomics

- [x] Provide thin and idiomatic access to Fetch.
- [x] Provide thin access to common events and browser APIs.
- [x] Integrate timers and observers where useful.
- [x] Support storage access through native browser APIs.
- [x] Avoid creating custom networking/cache/storage engines.
- [x] Ensure APIs are optional or tree-shakeable.
- [x] Document errors and browser compatibility.
- [x] Test native Fetch/error/abort, storage, timer, observer, and event behavior in Chromium.
- [x] Exercise the `fastui-browser` wasm wrappers directly in a generated browser application. *(`tests/browser/apps/wasm-runtime`; `npm run test:wasm-runtime`.)*

Deliverables: optional browser bindings and examples.

## Phase 10 — Optional router

- [x] Design a small router API.
- [x] Use native URL and History APIs.
- [x] Implement route matching and parameters.
- [x] Implement navigation and lifecycle.
- [x] Implement optional lazy route boundaries if useful.
- [x] Cooperate with browser history and restoration; do not replace browser mechanisms.
- [x] Verify router is absent from applications that don't use it.
- [x] Test native History navigation/back/forward/refresh and route matching/lazy-route states.
- [x] Exercise the `fastui-router` wasm wrapper end-to-end in a generated application. *(`tests/browser/apps/wasm-runtime`; `npm run test:wasm-runtime`.)*

Deliverables: optional router, router examples, browser tests.

## Phase 11 — Optional Worker integration

- [x] Evaluate actual use cases before designing abstractions.
- [x] Keep worker support separate from core.
- [x] Implement a thin integration for explicitly offloaded computation.
- [x] Avoid automatic worker creation or startup.
- [x] Support messages/errors and transferable data where appropriate.
- [x] Test native Worker lifecycle, error handling, responsiveness, and caller-owned unavailable fallback.
- [x] Exercise the `fastui-worker` wasm wrapper end-to-end in a generated application. *(`tests/browser/apps/wasm-runtime`; `npm run test:wasm-runtime`.)*
- [x] Benchmark worker startup and workload break-even point. *(Chromium startup and four payload/compute workloads; see the Phase 15 report.)*
- [x] Document when a Worker is not worthwhile.

Deliverables: optional worker utilities only if justified, examples and tests.

## Phase 12 — Optional PWA / Service Worker tooling

- [x] Define opt-in PWA configuration.
- [x] Integrate web app manifest without unnecessary framework runtime.
- [x] Generate application-specific Service Worker when enabled.
- [x] Generate asset manifest and cache versioning.
- [x] Implement conservative, transparent cache policy defaults.
- [x] Implement offline shell/fallback if configured.
- [x] Handle activation and old cache cleanup.
- [x] Keep SW registration asynchronous and off the UI critical path.
- [x] Support application-specific customization.
- [x] Document browser limitations, secure-context requirements, lifecycle, and debugging.
- [x] Test online, offline, update, stale cache, and failure scenarios. *(Chromium verifies first install/cache, offline shell and fallback, version update/stale-cache cleanup, and blocked `sw.js`.)*
- [x] Verify no PWA artifact or overhead is included when disabled.

Deliverables: optional PWA build tooling, generated artifacts, offline demo, tests and documentation.

## Phase 13 — SSR and hydration evaluation

- [x] Reassess whether SSR is required for target use cases.
- [x] Research implementation and payload/runtime tradeoffs.
- [x] Define hydration or activation consistency.
- [ ] Test mismatch handling and recovery. *(Deferred; SSR is not implemented)*
- [x] Avoid adding SSR complexity before core architecture is validated.
- [x] Keep SSR capability optional.
- [x] Document when SSR is useful and when static HTML is sufficient.

Deliverables: architecture decision and, if approved, prototype.

## Phase 14 — Development tools and diagnostics

- [x] Add compiler diagnostics.
- [x] Add development-only warnings.
- [x] Add optional reactive update tracing.
- [x] Add DOM binding inspection.
- [x] Add performance profiling hooks only in dev builds. *(Trace APIs provide minimal profiling hooks)*
- [x] Verify diagnostics are removed or minimized in production.
- [x] Test diagnostic accuracy and overhead.

Deliverables: optional DevTools/diagnostics.

## Phase 15 — Performance and compatibility validation

- [x] Add fixed benchmark workload names and payload reporting.
- [x] Browser static HTML and WASM activation/failure tests.
- [x] Measure local payload sizes, startup-to-WASM-activation, native DOM operations, JS heap snapshot, navigation, Rust scheduler updates, and Worker overhead. *(The DOM fixture is not a full compiled FastUI runtime app.)*
- [x] Include Vanilla DOM baselines for list replacement/keyed reuse and main-thread/Worker execution.
- [ ] Compare equivalent application workloads with Solid, Svelte, and selected Rust frameworks. *(Not installed locally.)*
- [x] Use identical workloads where possible.
- [ ] Include constrained hardware and representative browsers. *(Representative browsers now tested in `npm run test:cross-browser`; constrained hardware unavailable.)*
- [x] Analyze regressions and optimize only evidence-based hotspots. *(`docs/benchmarks/regression-analysis.md`; no regression found; no un-evidenced optimization.)*
- [x] Run Chromium accessibility smoke checks.
- [x] Validate compatibility across representative browsers. *(Cross-browser smoke in Chromium/Playwright + system Chrome + Microsoft Edge + Firefox + WebKit `npm run test:cross-browser`; full suite on Chromium/Edge; Safari itself unavailable on Windows; not on CI.)* `docs/benchmarks/cross-browser.json`.
- [x] Publish limitations and methodology.

Deliverables: benchmark report, compatibility matrix, regression thresholds.

## Phase 16 — Release readiness

- [x] Deliver the required documentation pages, guides, reference, and runnable examples.
- [x] Complete the documentation review items still pending in `DEVELOPER_DOCS_PLAN.md`. *(screenshots current + beginner-clarity review; see `docs/screenshots.md`.)*
- [x] Run available unit, compiler, build, lint and WASM checks.
- [x] Run available integration and browser/PWA artifact checks.
- [x] Run local Chromium performance timing and browser lifecycle checks. *(Measurements are local and are not stable-runner or cross-device results.)*
- [x] Audit dependencies and workspace package usage.
- [x] Audit third-party licenses. *(cargo-license inventory generated)*
- [x] Review API stability and breaking-change policy.
- [x] Verify starter and hello-world build flows.
- [x] Validate installation and deployment instructions.
- [x] Create release notes and known limitations.
- [x] Build a starter application.
- [x] Confirm no unused optional features affect minimal output.

Deliverables: release candidate, documentation, examples, test evidence, known limitations.

## Progress tracking

Maintain `IMPLEMENTATION_STATUS.md`:
- Current phase.
- Completed checklist items.
- Pending work.
- Commands run and results.
- Known failures.
- Architecture decisions.
- Next concrete task.

## Change management

- Prefer small, reviewable commits/changes.
- Do not silently alter architectural constraints.
- If a goal conflicts with implementation realities, document the evidence, alternatives, and proposed change.
- Keep the project compiling after each meaningful milestone.
- Never claim a test, benchmark, or compatibility check passed unless actually executed.


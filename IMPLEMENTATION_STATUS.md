# Implementation Status

## Current phase

Phase 16 — Release readiness (prototype; local verification complete, release gaps remain)

## Completed work

- Read `GOALS.md`, `IMPLEMENTATION_PLAN.md`, `TEST_PLAN.md`, and `DEVELOPER_DOCS_PLAN.md` completely.
- Completed and verified Phase 0 reconnaissance.
- Confirmed the repository is a planning-only workspace with no existing source or build files.
- Inspected the Rust, Node.js, Git, WASM, browser, and package-tool environment.
- Identified Chromium/Edge browser installations and missing WASM/browser automation tools.
- Installed the `wasm32-unknown-unknown` Rust target.
- Created an empty Cargo workspace scaffold and contributor setup guidance.
- Created benchmark methodology and architecture decision records.
- Recorded framework and ecosystem alternatives.
- Defined the initial Rust-oriented `view!` syntax direction and deferred parser implementation to Phase 2.
- Created a Cargo workspace with `fastui-cli` and `examples/hello-world`.
- Implemented `fastui new`, `fastui build`, `fastui dev`, `fastui check`, and help usage.
- Created static-before-WASM hello-world HTML and dependency-free WASM activation.
- Established the GNU host toolchain for reproducible native checks in this environment.
- Documented beginner setup and syntax direction.
- Added the `fastui-compiler` parser and IR crate.
- Implemented static elements, text, expressions, attributes, properties, events, components,
  `{#if}` directives, and `{#for}` directives.
- Added source locations and actionable parser diagnostics.
- Added `fastui parse` and `.fastui` scanning to `fastui check`.
- Added parser unit and fixture tests.
- Added static HTML generation with text and attribute escaping.
- Added `fastui emit-html`.
- Integrated `app.fastui` into `fastui build` through `<!--fastui-static-->`.
- Added static-only rendering behavior for dynamic nodes and components.
- Documented progressive static-to-WASM activation.
- Added `fastui-runtime` with typed signals and dependency-tracking effects.
- Implemented synchronous reads/writes, dependency rerun, conditional dependency cleanup,
  update mutation, effect disposal, and reentrant-write protection.
- Added browser-only direct DOM helpers using thin `wasm-bindgen` and `web-sys` bindings.
- Added compiler `DomInstruction` generation for elements, text, attributes, properties,
  events, conditionals, and list templates.
- Added lifecycle handles for event listeners, conditional regions, and text lists.
- Added explicit `batch(operation)` deduplication for invalidated effects.
- Implemented nested batch depth, deterministic first-invalidation flush order,
  queued-effect removal on disposal, and synchronous reentrant protection.
- Added typed `Component<P>` lifecycle handles.
- Added nested lifecycle children, effects, callbacks, cleanup functions and event emission.
- Added compiler component mount instructions with props, properties, events and children.
- Added release profile optimization and raw artifact reporting.
- Added reproducible Node zlib gzip/Brotli reporting.
- Measured the minimal hello-world release artifacts.
- Added the opt-in `fastui-browser` crate.
- Added thin native Fetch, abort, timer, storage, event, and observer lifecycle helpers.
- Added opt-in `fastui-router` with static and parameter matching, query/hash parsing,
  wildcard fallback, and native History/Location integration.
- Added opt-in `fastui-worker` with explicit spawn, native message/error listeners,
  normal and transferable-message posting, termination and cleanup.
- Added opt-in PWA configuration, manifest, asset manifest, generated Service Worker,
  cache cleanup and non-blocking registration.
- Completed an evidence-based SSR/hydration evaluation.
- Documented the decision to remain static-HTML-first and defer full SSR.
- Added cfg-gated development warnings and DOM binding inspection.
- Added cfg-gated reactive effect tracing.
- Verified full release workspace build separation.
- Added fixed benchmark workload names and a reproducible payload report script.
- Generated a Phase 15 JSON report and compatibility limitation matrix.
- Added release notes, known limitations, and API stability policy.
- Audited workspace package metadata and dependency graph.
- Verified starter creation and standalone WASM build.
- Added release verification commands to contributor documentation.
- Added Playwright browser suites and GitHub Actions CI.
- Added Chromium static/WASM activation/failure and PWA artifact browser checks.
- Added native form validation browser check.
- Added native router, Worker, Storage, and Timer browser checks.
- Added lazy route loading state and failure tests.
- Added a static/dynamic optimization report that counts proven static subtrees and dynamic regions.
- Added Chromium DOM mutation and browser timing fixture.
- Added fixed workload fixtures for counter, conditional, list, signals, navigation,
  Worker and PWA scenarios.
- Added Chromium route, Worker, form, browser API and accessibility tests.
- Verified static HTML hoisting only for IR-proven static subtrees; expression constant folding is deferred.
- Added basic Chromium accessibility smoke coverage.
- Added cargo-license inventory and `npm run license:audit`.
- Installed Playwright and Chromium browser testing.
- Verified static HTML, successful WASM activation and WASM-failure fallback in Chromium.
- Verified PWA manifest and registration script delivery in Chromium.
- Installed cargo-license and generated a runtime dependency license inventory.
- Fixed PWA registration secure-context/update reload behavior, Service Worker navigation fallback,
  and dev-server query-string/static-asset handling.
- Added compiler dependency/unsafe-construct analysis, literal folding and dead conditional
  elimination tests; added derived, repeated-dependency, error, leak, and keyed-diff runtime tests.
- Added a direct dev-server regression test for query stripping, missing asset 404s, and SPA route
  fallback.
- Added full Chromium PWA install/cache/offline/update/failure coverage and a caller-owned Worker
  fallback smoke test.
- Added installation, tutorial, API reference, guides, performance, compatibility, troubleshooting,
  and docs landing pages; validated all 11 example builds.
- Added local Rust/Chromium benchmark measurements and refreshed the JSON/Markdown report with
  actual environment metadata and explicit limitations.

## Remaining tasks

- **Phase 5/9/10/11 browser integration:** generated applications do not yet execute the wasm
  runtime/browser/router/Worker wrappers. Native Chromium API smoke tests pass, but Rust wrapper
  integration does not. Class/style updates and keyed DOM identity are not browser-verified.
- **Phase 6:** Rust batching vs direct effect benchmarks are measured; browser batching against the
  actual FastUI runtime remains blocked on generated-runtime integration.
- **Phase 12:** Chromium install/cache/offline/update/stale-cache/blocked-registration lifecycle
  passes. Failed `cache.addAll` install behavior remains untested.
- **Phase 13:** SSR/hydration and mismatch recovery remain intentionally deferred per ADR 0006.
- **Phase 15:** local Chromium and Rust timings are recorded. Stable-runner, constrained-device,
  cross-browser, full application rendering, and external framework comparisons remain pending.
- **Phase 16/docs:** screenshot/demo review and beginner-clarity review remain unchecked. Third-party
  license legal review is also pending.

## Latest verification (2026-12-01)
### This change set (wasm-runtime integration + remaining unchecked items)

New generated wasm-bindgen app `tests/browser/apps/wasm-runtime`, pipeline `scripts/build-wasm-app.js`,
`wasm-bindgen-cli` 0.2.130, `fastui-browser` `events::observers::mutation`, scripts
`build-wasm-app`/`test:wasm-runtime`/`benchmark:runtime`/`test:cross-browser`/`screenshots`, docs
`docs/wasm-runtime.md` + `docs/screenshots.md` + `docs/benchmarks/{runtime-batching,cross-browser,regression-analysis}`,
ADR 0004/0005 updates, known-limitations + beginner-clarity fixes, PWA failed-`cache.addAll` test,
keyed-identity + class/style + loading-hint + unused-optional-module tests.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed. |
| `cargo test --workspace` | Passed (GNU toolchain). |
| `cargo check --workspace --target wasm32-unknown-unknown` | Passed. |
| `cargo build --workspace --release` | Passed. |
| `npm run test:wasm-runtime` | Passed: 6 Chromium tests (reactive+DOM, class/style, keyed identity, fetch/error/abort/storage, event+observer cleanup, router, worker). |
| `npm run test:wasm-runtime` on Microsoft Edge | Passed: 6 tests. |
| `npm run test:cross-browser` | Passed: Chromium(Playwright)+Chrome+Edge+Firefox+WebKit. `docs/benchmarks/cross-browser.json`. |
| `npm run benchmark:runtime` | Passed: direct N vs batched 1 effect-run; `docs/benchmarks/runtime-batching.json`. |
| `npm run test:pwa` | Passed incl. failed `cache.addAll`. |
| `npm run test:browser` | Passed: 5 tests. |
| `npm run benchmark` | Passed; regenerated `docs/benchmarks/phase15-report.json`. |
| `npm run screenshots` | Passed; `docs/screenshots/`. |
| `npm run docs:check-links` | Passed. |
| `cargo install wasm-bindgen-cli --version 0.2.130 --locked` | Passed (prebuilt binary on Windows; `dlltool` issue on GNU noted). |

On this Windows machine, the CI-equivalent Rust checks below used
`RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` because the default MSVC linker is unavailable.
GitHub's Ubuntu runners use the `stable` Linux host toolchain directly.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed. |
| `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu cargo test --workspace` | Passed: 64 unit/fixture tests, including the dev-server regression test. This Windows host lacks the MSVC `link.exe`. |
| `cargo test --workspace` without the override | Failed because `link.exe` is unavailable for the default Windows MSVC toolchain; set up Visual Studio C++ Build Tools or use the documented GNU override. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` | Passed. |
| `cargo build --workspace --release` | Passed. |
| `cargo run -- inspect examples/counter/app.fastui` and release equivalent | Passed; debug prints warnings/DOM instructions, release prints only that inspection is development-only. |
| All 8 Chromium Playwright specs | Passed sequentially: 10 test cases, including static-node identity, API/router/Worker/accessibility smoke tests, and PWA lifecycle. |
| `npm run test:pwa` | Passed: install/cache/offline shell/assets/fallback/update/stale-cache/blocked-script journey, including the hardened runner. |
| `npm run benchmark` | Passed; generated real local Rust/Chromium distributions in `docs/benchmarks/phase15-report.json`. |
| `npm run examples:check` | Passed: all 11 examples parsed and built. |
| `npm run docs:check-links` | Passed: all local links in 44 Markdown files resolve. |

## Historical tests and commands (prior phases)

The entries below record earlier phase results. Their pending/failed statements are historical and
are superseded by the latest verification table above where the same check was rerun.

| Command | Result |
|---|---|
| Repository file listing | Found only the four authority plans and `README.md`; no source tree. |
| `rustc --version` | Rust 1.100.1 installed. |
| `cargo --version` | Cargo 1.100.1 installed. |
| `rustup show active-toolchain` | `stable-x86_64-pc-windows-msvc`. |
| `rustup target list --installed` | Initially only `x86_64-pc-windows-msvc`; no WASM target. |
| `rustup target add wasm32-unknown-unknown` | Passed; target installed. |
| `rustup target list --installed` | Passed; both `wasm32-unknown-unknown` and `x86_64-pc-windows-msvc` are installed. |
| `node --version` | Node.js v24.12.0. |
| `npm --version` | npm 11.6.2. |
| `pnpm --version` | Failed: pnpm is not installed. |
| `wasm-pack --version` | Missing. |
| `trunk --version` | Missing. |
| `wasm-bindgen-cli --version` | Missing. |
| `cargo-leptos --version` | Missing. |
| Browser executable checks | Microsoft Edge and Google Chrome installed; Firefox not found. |
| `git -C F:\wasmFramework status --short --branch` | Failed because the directory is not a Git repository. |
| `cargo metadata --no-deps --format-version 1` | Passed; confirmed an intentionally empty virtual workspace. |
| `cargo test --workspace` | Not runnable: the virtual workspace has no members. |
| `cargo fmt --all -- --check` | Not runnable: the virtual workspace has no targets. |
| `cargo fmt --all -- --check` | Passed after Phase 1 implementation. |
| `cargo test --workspace` | Passed: 2 CLI tests passed; the hello-world example had 0 tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` | Passed. |
| `cargo run -p fastui-cli -- build examples/hello-world` | Passed; generated HTML, JS, and WASM under `examples/hello-world/dist/`. |
| `cargo run -p fastui-cli -- dev examples/hello-world` | Passed; `/` and `/app.wasm` returned HTTP 200 with HTML and `application/wasm`. |
| `cargo run -p fastui-cli -- new phase1-sample` | Passed; created a standalone hello-world project. |
| `cargo run -p fastui-cli -- build phase1-sample` | Passed; standalone project generated `dist/`. |
| Headless Edge/Chrome `--dump-dom` probes | No DOM output was captured, so browser activation is not marked passed. |
| `cargo fmt --all -- --check` (Phase 2 final) | Passed. |
| `cargo test --workspace` (Phase 2 final) | Passed: 2 CLI tests, 10 compiler unit tests, 2 parser fixture tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 2 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 2 final) | Passed. |
| `cargo run -p fastui-cli -- parse crates/compiler/tests/fixtures/valid.fastui` | Passed; parsed 1 root node. |
| `cargo run -p fastui-cli -- check` | Passed; workspace tests passed and 1 `.fastui` fixture was parsed. |
| `cargo test --workspace` (Phase 3 final) | Passed: 2 CLI tests, 14 compiler unit tests, 2 parser fixtures, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 3 final) | Passed. |
| `cargo fmt --all -- --check` (Phase 3 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 3 final) | Passed. |
| `cargo run -p fastui-cli -- emit-html ...valid.fastui` | Passed; emitted static `<main>` shell. |
| `cargo run -p fastui-cli -- build examples/hello-world` | Passed; `dist/index.html` contains generated `<h1>Hello, FastUI</h1>` and no marker. |
| `cargo test --workspace` (Phase 4 final) | Passed: 2 CLI tests, 14 compiler unit tests, 2 parser fixtures, 7 runtime tests, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 4 final) | Passed after removing one unused `mut`. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 4 final) | Passed. |
| `cargo test --workspace` (Phase 5 final) | Passed: 2 CLI tests, 16 compiler unit tests, 2 parser fixtures, 7 runtime tests, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 5 final) | Passed. |
| `cargo fmt --all -- --check` (Phase 5 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 5 final) | Passed. |
| `cargo run -p fastui-cli -- build examples/hello-world` | Passed. |
| `cargo test --workspace` (Phase 6 final) | Passed: 2 CLI tests, 16 compiler unit tests, 2 fixtures, 11 runtime tests, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 6 final) | Passed. |
| `cargo fmt --all -- --check` (Phase 6 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 6 final) | Passed. |
| `cargo test --workspace` (Phase 7 final) | Passed: 2 CLI tests, 17 compiler unit tests, 2 parser fixtures, 14 runtime tests, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 7 final) | Passed. |
| `cargo fmt --all -- --check` (Phase 7 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 7 final) | Passed. |
| `cargo run -p fastui-cli -- build examples/hello-world` (Phase 8) | Passed. |
| `cargo run -p fastui-cli -- size examples/hello-world` (Phase 8) | Passed; raw report 385/658/96 bytes. |
| `node scripts/size-report.js examples/hello-world/dist` (Phase 8) | Passed; measured gzip/Brotli values. |
| `cargo test --workspace` (Phase 8 final) | Passed: 2 CLI tests, 17 compiler unit tests, 2 parser fixtures, 14 runtime tests, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 8 final) | Passed in this pass. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 8 final) | Passed in this pass. |
| `cargo check --package fastui-browser --target wasm32-unknown-unknown` (Phase 9) | Passed; compile warning cleanup follow-up completed. |
| `cargo test --workspace` (Phase 9) | Passed. |
| `cargo clippy --package fastui-browser --target wasm32-unknown-unknown -- -D warnings` (Phase 9 final) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 9 final) | Passed. |
| `cargo fmt --all -- --check` (Phase 9 final) | Passed. |
| `cargo test --workspace` (Phase 10) | Passed: 5 router tests plus existing workspace tests. |
| `cargo check --package fastui-router --target wasm32-unknown-unknown` (Phase 10) | Passed after removing one unused import. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 10) | Passed. |
| `cargo fmt --all -- --check` (Phase 10) | Passed. |
| `cargo test --workspace` (Phase 11) | Passed: 3 Worker protocol tests plus existing workspace tests. |
| `cargo check --package fastui-worker --target wasm32-unknown-unknown` (Phase 11) | Passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 11) | Passed. |
| `cargo fmt --all -- --check` (Phase 11) | Passed. |
| PWA-enabled temporary build | Passed; generated manifest, asset manifest, SW and registration artifacts. |
| PWA disabled rebuild | Passed; stale PWA artifacts removed and no PWA files remained. |
| `cargo test --workspace` (Phase 12) | Passed: 4 PWA tests plus existing workspace tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 12) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 12) | Passed. |
| Phase 13 documentation review | Passed; static-HTML-first decision recorded in ADR 0006. |
| `cargo test --workspace` (Phase 13) | Passed; no SSR implementation was claimed. |
| `cargo fmt --all -- --check` (Phase 13) | Passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 13) | Passed. |
| `cargo test --workspace` (Phase 14) | Passed: 18 compiler tests, 15 runtime tests, PWA/router/Worker suites and fixtures. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 14) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 14) | Passed. |
| `cargo build --workspace --release` (Phase 14) | Passed; diagnostics remain cfg-gated. |
| `npm run benchmark` (Phase 15) | Passed; generated payload report and explicit not-measured fields. |
| Browser timing/compatibility benchmarks (Phase 15) | Not run; browser automation and stable runner unavailable. |
| `cargo run -p fastui-cli -- new phase16-starter` | Passed. |
| `cargo run -p fastui-cli -- build phase16-starter` | Passed; standalone starter generated `dist/`. |
| Starter cleanup | Passed; temporary project removed. |
| `cargo metadata --format-version 1 --no-deps` | Passed; workspace package graph recorded. |
| `cargo build --workspace --release` | Passed. |
| `cargo test --workspace` (Phase 16) | Passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` (Phase 16) | Passed. |
| `cargo fmt --all -- --check` (Phase 16) | Passed. |
| `cargo check --workspace --target wasm32-unknown-unknown` (Phase 16) | Passed. |
| `npm run benchmark` (Phase 16) | Passed. |
| `npm run test:browser` (Phase 16) | Passed: 3 Chromium tests. |
| `npm run test:pwa` (Phase 16) | Passed: PWA artifact browser test. |
| PWA registration-ready/controllerchange implementation | Implemented and included in artifact build. Strict offline lifecycle remains unverified. |
| `npm run test:forms` (Phase 16) | Passed: native form validation. |
| `npm run test:browser-apis` (Phase 16) | Passed: storage and timer smoke test. |
| `npm run test:router` (Phase 16) | Passed: URL/query/hash and History navigation. |
| `npm run test:worker` (Phase 16) | Passed: explicit Worker message/termination journey. |
| `npm run test:performance` (Phase 16) | Passed: Chromium DOM mutation fixture. |
| `cargo test -p fastui-router` | Passed: 7 route/lazy-route tests. |
| `cargo test -p fastui-compiler` | Passed: 19 compiler tests plus 2 fixture tests. |
| PWA controller readiness implementation | Updated: registration waits for ready and listens for controllerchange. |
| PWA offline reload lifecycle | Not yet browser-verified; strict offline journey remains pending. |
| `npm run test:forms` (Phase 16) | Passed: native browser form validation. |
| `npm run test:browser-apis` (Phase 16) | Passed: browser Storage and Timer APIs. |
| `npm run docs:check-links` (Phase 16) | Passed: 34 Markdown files. |
| `npm run test:forms` (Phase 16) | Passed: native browser form validation. |
| `npm run license:audit` (Phase 16) | Passed; license inventory regenerated. |
| `cargo-license --avoid-dev-deps --manifest-path Cargo.toml --json --output docs/licenses.json` | Passed; license inventory generated. |
| `.github/workflows/ci.yml` | Added; not executed locally by GitHub Actions. |

## Test results

- Latest complete validation is captured in the 2026-12-01 verification table above.
- Rust unit/compiler/fixture suites, sequential Chromium suites, all 11 example builds, local
  benchmark generation, and Markdown link validation passed in this work period.
- The runtime wasm bindings compile, but generated browser applications do not yet exercise the
  wasm runtime/browser/router/Worker wrappers end-to-end.
- Performance results are local distributions, not stable-runner thresholds or framework claims.

## Known issues

- `.fastui` expressions remain opaque text; Rust expression validation/type-checking is not
  implemented.
- The direct DOM helpers and compiler instructions are not yet integrated into generated apps as a
  complete reactive runtime.
- Browser class/style bindings, keyed list DOM identity, and wasm browser/router/Worker wrappers are
  not browser-verified. Existing API/router/Worker checks mostly exercise native browser APIs.
- PWA first install/cache/offline/update/stale-cache and blocked-registration journeys pass in
  Chromium; failure during `cache.addAll` remains untested.
- Only Chromium 158.0.8127.88 was exercised. Edge is installed but untested; Firefox was not found
  and Safari was not probed.
- The benchmark report is one local Windows/Chromium run with small synthetic workloads. It does not
  include stable hardware, a complete compiled application, or external framework comparisons.
- This Windows environment lacks the MSVC linker. The project now pins the cross-platform
  `stable` channel; local GNU-host builds require `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`.
- SSR/hydration and mismatch handling remain intentionally deferred.
- Third-party license inventory exists; legal notice review remains required before distribution.

## Architecture decisions

See `docs/architecture/decisions/`:

- 0001: Rust and wasm32 browser compilation.
- 0002: Direct DOM through thin wasm-bindgen/web-sys bindings.
- 0003: Rust-oriented `.fastui` markup and `view!`-inspired syntax direction.
- 0004: Cargo plus a small FastUI CLI/build layer; defer Trunk and wasm-bindgen-cli dependencies.
- 0005: Cargo tests plus Playwright in CI/local workflows; wasm-bindgen browser-test runner remains
  unavailable, so current browser tests do not invoke the Rust wasm wrappers.

Key constraint: compiler instructions and direct DOM helpers exist, but generated apps do not yet
execute the full Rust reactive runtime. Browser validation must distinguish native API smoke tests
from actual wrapper integration.

Phase 13 decision: use static HTML plus browser activation by default; keep full SSR/hydration
optional and defer it until measurable requirements justify server/client state complexity.

Phase 14 decision: development warnings and tracing are cfg-gated by `debug_assertions`;
production builds compile the core path without trace/warning APIs.

Phase 15 decision: publish local Rust/Chromium measurements with sample counts and limitations;
defer cross-device/browser and external framework comparisons until those environments are
available.

Phase 16 decision: keep this explicitly labeled as a prototype. Chromium PWA lifecycle coverage
and local benchmark measurements now exist, but runtime wrapper integration, cross-browser and
stable performance evidence, documentation review, and license legal review remain open.


## Framework-comparison performance test (separate sub-folder)

`tests/performance/framework-comparison/` compares an app made with **FastUI (wasm)** vs a **normal
web app with plain JS** (no framework), equivalent workloads, `npm run perf:compare`
(`scripts/perf-compare.js`). Output `tests/performance/framework-comparison/perf-report.json` +
`perf-report.md`. **Local single-run; no superiority claim.** Recorded: FastUI app larger payload +
slower startup (WASM); update latency ~comparable; equal DOM mutations; not vs Solid/Svelte/Leptos.

## Critical-workflow review

`docs/reviews/critical-workflows-review.md`: documented + automated review of critical demo
workflows; `TEST_PLAN.md` manual human review remains open.
## Next task

Integrate the wasm DOM/reactivity bindings into a generated browser example, then add browser tests
for class/style updates, keyed-node identity, and the optional browser/router/Worker wrappers.
Re-run measurements on a stable runner before making performance claims.





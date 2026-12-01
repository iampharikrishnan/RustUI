# FastUI — Developer Documentation Plan

## 1. Documentation goal

Documentation should help a developer with basic Rust and HTML knowledge build, understand, debug, deploy, and optimize a FastUI application without needing to understand the framework internals.

Documentation should be practical, accurate, concise where possible, and backed by runnable examples. Every documented API must exist and every code example must be validated against the actual implementation.

## 2. Audience

1. Beginners building their first FastUI app.
2. Rust developers new to browser UI development.
3. Web developers new to Rust/WASM.
4. Experienced developers building larger applications.
5. Developers deploying static sites or PWAs.
6. Contributors who need architecture and implementation details.

## 3. Documentation site structure

### Start here
- What is FastUI?
- Why FastUI?
- Installation and prerequisites.
- Create your first application.
- Run locally.
- Build for production.
- Project structure.
- 10-minute tutorial.

### Fundamentals
- FastUI mental model.
- How views and markup work.
- State and signals.
- Reactive expressions.
- Events.
- Attributes and properties.
- Conditional rendering.
- Lists.
- Components and composition.
- Lifecycle and cleanup.
- Styling with standard CSS.
- Forms and input handling.
- Error handling.

### API reference
- Core syntax.
- State/signals.
- Components.
- Events.
- DOM bindings.
- Lifecycle.
- Browser bindings.
- CLI.
- Compiler/build configuration.
- Optional module APIs.

### Guides
- Fetch data from APIs.
- Loading and error states.
- Forms.
- Reusable components.
- Lists and filtering.
- Search.
- Modal/dialog patterns.
- Responsive UI with CSS.
- Routing.
- Lazy loading.
- Browser storage.
- Web workers.
- PWA/offline.
- SSR/hydration, if supported.
- Accessibility.
- Performance.
- Deployment.

### Advanced
- Compiler behavior.
- Static analysis.
- Optimization modes.
- Generated output.
- WASM loading.
- Fine-grained reactivity.
- Browser execution model.
- Optional modules.
- Performance measurements.
- Debugging.
- Architecture and decision records.

### Reference
- Syntax reference.
- CLI commands.
- Configuration reference.
- Browser compatibility.
- Feature support matrix.
- Troubleshooting.
- Migration guides.
- FAQ.
- Glossary.

### Contributing
- Repository setup.
- Build and test.
- Compiler development.
- Runtime development.
- Architecture.
- Testing.
- Benchmarking.
- Coding style.
- Pull request process.
- Release process.

## 4. Beginner learning path

The tutorial sequence should be:

1. Install prerequisites.
2. Create a project.
3. Run development server.
4. Build a static page.
5. Add a state variable.
6. Update state with a button.
7. Bind state to text.
8. Use conditionals.
9. Render a list.
10. Handle input/form.
11. Create a reusable component.
12. Fetch data.
13. Add navigation if needed.
14. Build and deploy.
15. Optional: add PWA/offline support.

Each tutorial should have:
- Goal.
- Prerequisites.
- Steps.
- Complete runnable code.
- Explanation.
- Expected result.
- Common errors.
- Next step.

## 5. Required tutorial examples

Maintain a set of example applications:
- Hello world.
- Counter.
- Todo/list.
- Form validation.
- API data viewer.
- Search/filter.
- Multi-component application.
- Router example.
- PWA offline example.
- Worker example, if supported.
- Accessibility-focused example.

Examples should be tested in CI or through a documented validation workflow.

## 6. Concepts documentation

### Reactivity
Explain:
- What state is.
- How bindings update.
- Why updates are fine-grained.
- How dependencies are determined.
- When cleanup occurs.
- Avoid confusing developers with compiler internals too early.

### DOM model
Explain:
- FastUI uses the real DOM.
- No Virtual DOM.
- Static content can be rendered before runtime activation.
- Browser CSS, layout, paint and compositing remain browser-owned.
- How bindings and events are activated.

### Components
Explain:
- Composition.
- Props.
- Events.
- Children/slots if supported.
- Lifecycle.
- Reuse.
- Avoid unnecessary abstraction.

### Styling
Teach ordinary CSS first. Document CSS scope/behavior only if FastUI adds it. Avoid inventing a proprietary styling system unless there is a clear reason.

## 7. Browser API guides

Provide thin, practical examples for:
- Fetch.
- Events.
- Storage.
- Timers.
- Observers.
- Workers.
- History/router.
- Service Workers.

Explain when to use native browser APIs directly and when FastUI convenience APIs are helpful.

## 8. PWA documentation

The PWA guide must explain:
- What a PWA is.
- What Service Workers do.
- PWA features and browser support limitations.
- HTTPS/secure context requirements.
- Installation manifest.
- Enabling FastUI PWA tooling.
- Generated files.
- Cache policy.
- Offline shell.
- Cache version updates.
- Service Worker lifecycle.
- Debugging.
- Testing offline.
- How to disable PWA support.
- Push/background sync support limitations if exposed.

Clearly state that Service Worker registration is optional and must not block the main UI.

## 9. Performance guide

Teach practical performance rather than framework hype:
- How FastUI loads.
- Static content and WASM initialization.
- Bundle size.
- Lazy modules.
- DOM update patterns.
- Avoiding layout thrashing.
- Browser profiling.
- Memory profiling.
- Benchmark methodology.
- Workers and break-even considerations.
- Why WASM isn't automatically faster than JS.
- How to report performance issues.

## 10. Troubleshooting

Include:
- Rust toolchain issues.
- WASM target setup.
- Build failures.
- Compile diagnostics.
- Browser console errors.
- WASM initialization failures.
- Binding not updating.
- Event not firing.
- Lifecycle cleanup issues.
- Route refresh issues.
- Service Worker stale content.
- Cache invalidation.
- Offline debugging.
- Browser support issues.

## 11. API reference standards

Every API page must contain:
- Purpose.
- Signature.
- Parameters.
- Return value.
- Example.
- Behavior and lifecycle.
- Errors.
- Browser compatibility if applicable.
- Related APIs.

Do not document hypothetical or unimplemented APIs.

## 12. Documentation style

- Use plain language.
- Prefer short examples.
- Explain one concept at a time.
- Avoid jargon or define it.
- Use copy/paste runnable examples.
- Prefer complete examples over fragments where helpful.
- Keep beginner content separate from advanced internals.
- Do not claim performance superiority without a cited benchmark.
- Clearly distinguish stable, experimental, and unsupported features.
- Avoid documenting implementation details as user-facing guarantees unless intended.

## 13. Documentation validation

- [x] Examples compile.
- [x] Tutorials run from a clean environment.
- [x] CLI commands are tested.
- [x] Links are checked.
- [x] API reference matches code.
- [x] Screenshots/demo output are current. *(`npm run screenshots`, `docs/screenshots.md`.)*
- [x] Browser compatibility is accurate.
- [x] Performance statements cite actual measurements.
- [x] PWA instructions tested offline in Chromium (`npm run test:pwa`).
- [x] Troubleshooting includes observed issues.
- [x] Docs are reviewed for beginner clarity. *(beginner-clarity review; fixed `begin-first-app` build commands; added `docs/wasm-runtime.md`.)*

## 14. Suggested release documentation deliverables

- Landing page.
- Installation guide.
- Quick start.
- Tutorial.
- Core concepts.
- API reference.
- Guides.
- Examples.
- CLI reference.
- PWA guide.
- Performance guide.
- Compatibility matrix.
- Troubleshooting.
- Contributor guide.
- Architecture overview.
- Release notes.


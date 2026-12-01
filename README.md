# FastUI Implementation Blueprint

Give OpenCode these files as the project planning authority:

- `GOALS.md` — vision, goals, architectural constraints and non-goals.
- `IMPLEMENTATION_PLAN.md` — phased, checkbox-driven implementation roadmap.
- `TEST_PLAN.md` — test layers, acceptance criteria and benchmark methodology.
- `DEVELOPER_DOCS_PLAN.md` — documentation deliverables for framework users.

Suggested OpenCode instruction:

> Read all four blueprint files completely. Inspect the repository and environment before changing code. Treat GOALS.md as architectural authority. Implement one phase at a time in IMPLEMENTATION_PLAN.md, with tests from TEST_PLAN.md and docs updates from DEVELOPER_DOCS_PLAN.md. Create and maintain IMPLEMENTATION_STATUS.md. Do not mark tasks complete without verifying them. Do not implement the entire roadmap in one giant change. Research dependencies and relevant framework internals where needed, record decisions, build and test at each milestone, and prioritize correctness, simplicity, maintainability, and measured performance. If a plan detail is unresolved, propose alternatives and record the decision rather than silently inventing a complex solution.

## Phase 1 quick start

Build and serve the included hello-world application:

```powershell
cargo run -p fastui-cli -- build examples/hello-world
cargo run -p fastui-cli -- dev examples/hello-world
```

Open `http://127.0.0.1:4173`.

## Phase 2 parser

Parse a `.fastui` markup file and view parser diagnostics:

```powershell
cargo run -p fastui-cli -- parse crates/compiler/tests/fixtures/valid.fastui
```

The parser produces a structured IR for static nodes, expressions, attributes, properties,
events, components, conditionals, and lists.

## Phase 3 static HTML

Add `app.fastui` and a marker to `index.html`:

```html
<main>
  <!--fastui-static-->
</main>
```

Build the application:

```powershell
cargo run -p fastui-cli -- build examples/hello-world
```

Static content is inserted into `dist/index.html` and remains visible before WASM activation.

## Release status

FastUI is a prototype. Release notes, known limitations, and API stability are documented in:

- [Release notes](./docs/release-notes.md)
- [Known limitations](./docs/known-limitations.md)
- [API stability](./docs/api-stability.md)
- [Implementation status](./IMPLEMENTATION_STATUS.md)

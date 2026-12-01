# API Reference

Every entry below reflects implemented APIs verified in the current workspace. Experimental prototype APIs may change before a stable release (see [API stability](./api-stability.md)).

---

## Core Syntax & Compiler (`fastui-compiler`)

### `parse(source: &str) -> Result<Template, Diagnostic>`
- **Purpose:** Parse `.fastui` markup into a `Template` intermediate representation.
- **Parameters:** `source` — UTF-8 template source string.
- **Return value:** `Ok(Template)` or `Err(Diagnostic)` containing `message`, `span` (`line`, `column`), and optional `suggestion`.
- **Example:**
  ```rust
  let template = fastui_compiler::parse("<main><h1>{title}</h1></main>")?;
  ```
- **Errors:** Unmatched tags, missing `=`, invalid `{#for}` syntax, unknown directives, empty `{}`.
- **Related:** `analyze_template`, `optimize_template`, `render_static_html`.

### `analyze_template(template: &Template) -> StaticAnalysisReport`
- **Purpose:** Extract expression identifier dependencies, unused `{#for}` bindings, dead `{#if false}` branches, and unsupported/unsafe constructs (`<script>`, `<style>`, `prop:innerHTML`, `prop:outerHTML`, `javascript:` URLs).
- **Parameters:** `template` — parsed `Template`.
- **Return value:** `StaticAnalysisReport`.

### `optimize_template(template: &Template) -> Template`
- **Purpose:** Fold provable literal expressions (quoted string without escapes, `true`/`false`, integer literals) and eliminate `{#if false}` / unwrap `{#if true}` branches without altering observable behavior.
- **Parameters:** `template` — parsed `Template`.
- **Return value:** Optimized `Template`.

### `render_static_html(template: &Template) -> String`
- **Purpose:** Render static elements, static attributes, and text nodes to escaped HTML while omitting dynamic bindings, events, `{#if}`, `{#for}`, and component wrappers.
- **Behavior:** Escapes `&`, `<`, `>` in text and `&`, `<`, `>`, `"`, `'` in attributes.

### `generate_dom_instructions(template: &Template) -> Vec<DomInstruction>`
- **Purpose:** Lower a `Template` into direct DOM creation, attribute/property/event binding, conditional, list, and component mount instructions.

### `analyze_optimizations(template: &Template) -> OptimizationReport`
- **Purpose:** Count `static_subtrees`, `dynamic_nodes`, and `static_html_bytes`.

---

## Reactive Runtime (`fastui-runtime`)

### `signal<T>(initial: T) -> Signal<T>`
- **Purpose:** Create a typed reactive state container.
- **Methods:**
  - `Signal::get(&self) -> T` — clones value and registers dependency on the active `Effect`.
  - `Signal::set(&self, value: T)` — replaces value and notifies subscribed effects.
  - `Signal::update(&self, operation: impl FnOnce(&mut T))` — mutates value in place and notifies subscribers.
- **Behavior:** Synchronous, single-threaded; guards against reentrant effect loops.

### `Effect::new(closure: impl FnMut() + 'static) -> Effect`
- **Purpose:** Run `closure` immediately, track read `Signal`s dynamically, and rerun on invalidation.
- **Methods:** `dispose(&mut self)`, `is_active(&self) -> bool`.
- **Lifecycle:** Dropping or calling `dispose()` removes all signal subscriptions and queued batch entries.

### `derived<T: Clone + PartialEq + 'static>(compute: impl Fn() -> T + 'static) -> Derived<T>`
- **Purpose:** Memoized computed value backed by an internal `Effect` and `Signal`.
- **Methods:** `get(&self) -> T`, `dispose(&mut self)`.
- **Behavior:** Downstream dependents rerun only when the computed `T` changes (`!=`).

### `batch(operation: impl FnOnce())`
- **Purpose:** Defer effect reruns until the outermost `batch` exits, deduplicating effects in first-invalidation order.
- **Behavior:** Nestable; disposed effects are removed from the queue before flushing.

---

## Components & Lifecycle (`fastui-runtime`)

### `Component<P>` and `Lifecycle`
- **Signature:**
  - `Component::new(props: P) -> Component<P>`
  - `props(&self) -> &P`
  - `track_effect(&mut self, effect: Effect)`
  - `add_child<C: Lifecycle + 'static>(&mut self, child: C)`
  - `add_cleanup(&mut self, cleanup: impl FnOnce() + 'static)`
  - `on_event(&mut self, name: impl Into<String>, callback: impl FnMut() + 'static)`
  - `emit_event(&mut self, name: &str)`
  - `Lifecycle::dispose(&mut self)` / `is_disposed(&self) -> bool`
- **Lifecycle:** Dropping or disposing recursively disposes children, effects, and cleanup closures.

---

## Browser Direct DOM (`fastui_runtime::dom`, `wasm32` only)

- `document() -> Document`
- `create_element(name: &str) -> Element`
- `create_text(value: &str) -> Text`
- `set_attribute(element: &Element, name: &str, value: &str)`
- `bind_attribute<T: Clone + ToString + 'static>(element: Element, name: String, signal: Signal<T>) -> Effect`
- `set_property(element: &Element, name: &str, value: JsValue)`
- `bind_property<T: Clone + ToString + 'static>(element: Element, name: String, signal: Signal<T>) -> Effect`
- `bind_boolean_property(element: Element, name: String, signal: Signal<bool>) -> Effect`
- `bind_text<T: Clone + ToString + 'static>(node: Text, signal: Signal<T>) -> Effect`
- `toggle_class(element: &Element, class_name: &str, active: bool)`
- `bind_class(element: Element, class_name: String, signal: Signal<bool>) -> Effect`
- `set_style(element: &HtmlElement, property: &str, value: &str)`
- `bind_style<T: Clone + ToString + 'static>(element: HtmlElement, property: String, signal: Signal<T>) -> Effect`
- `EventBinding::on(target, event_name, callback)` — detaches listener on drop.
- `ConditionalBinding::on(parent, anchor, content, signal)` — inserts/removes `content` without recreating static nodes.
- `TextListBinding::on(parent, signal)` — replaces text nodes when list changes.
- `KeyedListBinding::on(parent, signal, render)` — preserves DOM node identity across insertions, removals, and reorders using `plan_keyed_list_diff`.

---

## Optional Modules

- **`fastui-browser`** (`wasm32`): `fetch::Request::{new, abort, signal, text}`, `fetch::timer::{Timeout, Interval}`, `fetch::storage::{local, get, set, remove}`, `fetch::events::Listener`, `fetch::events::observers::disconnectable`. See [Browser APIs](./browser-apis.md).
- **`fastui-router`**: `match_route`, `split_location`, `parse_query`, `LazyRoute`, `browser::{current_location, push, replace, back, forward, PopStateListener}`. See [Routing](./routing.md).
- **`fastui-worker`**: `WorkerRequest`, `WorkerResult`, `browser::WorkerHandle::{spawn, post, post_with_transfer, terminate}`. See [Workers](./workers.md).
- **`fastui-pwa`**: `PwaConfig::{from_json, manifest_json}`, `asset_manifest_json`, `service_worker_js`. See [PWA](./pwa.md).

---

## CLI Commands (`fastui-cli`)

- `fastui new <name>` — scaffold a minimal standalone project.
- `fastui build [dir]` — compile release WASM, render static `app.fastui`, generate optional PWA files into `dist/`.
- `fastui dev [dir]` — build and serve `dist/` at `http://127.0.0.1:4173`.
- `fastui check` — run `cargo fmt --check`, `cargo test --workspace`, and parse all `.fastui` files.
- `fastui parse <file>` — parse a `.fastui` file and print diagnostics.
- `fastui emit-html <file>` — analyze, optimize, and print static HTML.
- `fastui size [dir]` — build release artifacts and report raw byte sizes.
- `fastui inspect <file>` — print development warnings and DOM instructions (debug builds only).
- `fastui help` — display CLI usage.

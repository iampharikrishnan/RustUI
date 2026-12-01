# Direct DOM Bindings

## Model

FastUI generates direct DOM operations. Ordinary updates do not use a Virtual DOM or generic DOM
diffing. Static nodes are created once, and reactive effects update only their bound text,
attributes, properties, or regions.

## Runtime helpers

The browser-only `fastui_runtime::dom` module provides:

- `create_element`
- `create_text`
- `set_attribute`
- `bind_attribute`
- `set_property`
- `bind_property`
- `bind_boolean_property`
- `bind_text`
- `EventBinding`
- `ConditionalBinding`
- `TextListBinding`

The helpers use native `document`, `element`, event, and node APIs through `wasm-bindgen` and
`web-sys`.

## Compiler integration

The compiler emits `DomInstruction` values for:

- Element creation
- Static attributes
- Dynamic text
- Dynamic attributes
- Properties
- Events
- Conditional regions
- List item templates

The instruction stream is separate from runtime state and can be inspected or tested without
creating browser DOM.

## Lifecycle

Reactive bindings are backed by `Effect` handles. Disposing an effect removes signal dependencies.
Event bindings remove their native listener on drop. Conditional regions remove the content node
when false. Text-list updates currently replace text nodes, with stable node identity deferred to
the keyed-list design in later implementation.

## Component composition

Phase 7 provides a `Component<P>` lifecycle handle:

- Typed props are available through `props()`.
- `track_effect` owns an effect for the component lifetime.
- `add_child` owns nested lifecycle components.
- `add_cleanup` owns arbitrary resource cleanup.
- `on_event` and `emit_event` provide explicit callback passing.
- `Lifecycle::dispose` disposes all owned resources recursively.

Components do not create a framework component tree or virtual DOM. They are Rust lifecycle
owners around native DOM nodes and effects.

# Components and Composition

## Component handle

```rust
use fastui_runtime::{Component, Lifecycle};

struct ButtonProps {
    label: &'static str,
}

let mut button = Component::new(ButtonProps { label: "Save" });
button.on_event("activate", || println!("activated"));
assert_eq!(button.props().label, "Save");
button.emit_event("activate");
```

## Props

`Component<P>` owns typed props of type `P`. Use `props()` for immutable access. Props do not add
a runtime type registry or reflection system.

## Children

Pass a nested `Lifecycle` implementation with `add_child`. Parent disposal recursively disposes
children. Native DOM children remain owned by the browser; FastUI cleanup only removes effects,
listeners, and application-owned resources.

## Events

`on_event` registers an application callback. `emit_event` invokes it synchronously. Browser native
events remain handled by the browser and `EventBinding`.

## Lifecycle

- Construct: `Component::new(props)`
- Track: `track_effect`, `add_child`, `add_cleanup`
- Dispose: `Lifecycle::dispose`
- Drop: automatic disposal

Dropping or disposing a component prevents stale effect updates and disposes nested resources.

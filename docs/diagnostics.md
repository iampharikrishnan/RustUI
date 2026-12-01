# Development Diagnostics

## Compiler warnings

Development builds classify dynamic expressions, attributes, properties, events, conditionals,
iteration and components that require runtime activation.

Use:

```powershell
cargo run -p fastui-cli -- inspect crates/compiler/tests/fixtures/valid.fastui
```

The command prints:

- Development warning lines with source location.
- DOM binding instruction lines.
- Component mount summaries.

## Reactive tracing

Debug builds expose:

```rust
fastui_runtime::clear_reactive_trace();
// Run application behavior.
let trace = fastui_runtime::take_reactive_trace();
```

Trace entries identify effect runs. They are compiled out of release builds through
`cfg(debug_assertions)`.

## DOM binding inspection

`inspect_dom_instructions` is a debug-only compiler API. It describes create, text, attribute,
property, event, conditional, list, and component instructions without executing browser DOM.

## Production behavior

The trace API and development warning API are not included in release builds. Compiler error
diagnostics remain available in development and build tools because they are required to report
invalid source.

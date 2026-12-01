# FastUI Syntax Plan

## Status

Phase 2 provides a parser and intermediate representation (IR) for `.fastui` markup.
Code generation, reactive runtime updates, and macro integration remain later-phase work.

## Implemented markup syntax

```text
<main class="app">
  <h1>{title}</h1>
  {#if ready}
    {#for item in items}
      <li prop:hidden={item.hidden}>{item.name}</li>
    {/for}
  {/if}
</main>
```

Supported parser constructs:

- Static and nested HTML elements
- Static attributes: `name="value"`
- Dynamic attributes: `name={expression}`
- Properties: `prop:name={expression}`
- Events: `on:event={expression}`
- Dynamic text: `{expression}`
- Components: uppercase first element names
- Conditional directives: `{#if expression}...{/if}`
- Iteration directives: `{#for binding in expression}...{/for}`

## Initial Rust-oriented direction

FastUI should prefer a Rust macro with HTML-like markup:

```rust
let count = fastui::signal(0);

fastui::view! {
    <button on:click={move || count.update(|value| *value += 1)}>
        "Count: " {count.get()}
    </button>
}
```

## Phase 2 scope

The syntax prototype must define, test, and implement:

- Static elements and text
- Expressions and reactive bindings
- Attributes and properties
- Events
- Conditional rendering
- List rendering
- Component composition if retained by the syntax review

## Diagnostics

Compiler errors should include:

- A concise error summary
- Source filename and location
- Relevant source context
- An actionable suggestion where possible

No runtime template parsing or Virtual DOM is allowed.

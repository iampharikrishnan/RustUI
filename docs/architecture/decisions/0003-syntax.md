# ADR 0003: Language and Syntax

## Status

Accepted for the Phase 2 parser prototype: FastUI markup files use a custom `.fastui`
HTML-like syntax. Rust macro integration remains a later frontend evaluation.

## Options

1. Rust procedural macro with HTML-like `view!` syntax.
2. Custom `.fastui`/markup parser compiled to Rust.
3. Rust-only builder API.

## Tradeoffs

- A `view!`-style macro is familiar to Rust developers and can compile static markup directly.
- A custom markup language is approachable to HTML developers but adds parser/tooling complexity.
- A Rust-only builder API is simple to implement but may reduce beginner ergonomics.

## Recommendation

Use the custom `.fastui` parser as the first complete Phase 2 front-end. It keeps parser
logic separable from Rust proc-macro complexity and provides stable IR/codegen inputs.

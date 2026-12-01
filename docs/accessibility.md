# Accessibility Guide

FastUI uses real, standard HTML elements—so native browser semantics, keyboard navigation, and assistive technology work out of the box when you write semantic markup.

## Guidelines

1. **Semantic HTML first:** Use `<main>`, `<nav>`, `<h1>`–`<h6>`, `<button>`, `<a>`, and `<form>` rather than clickable `<div>` elements.
2. **Associate every input with a `<label>`:** Use `<label for="id">` and `<input id="id">`.
3. **Keyboard & focus management:** Keep interactive elements reachable via `Tab` and focus invalid or newly opened controls explicitly (`input.focus()`).
4. **Use ARIA sparingly:** Only add ARIA when native HTML lacks the semantic, such as `aria-live="polite"` on dynamic status regions (`#status`).
5. **Reduced motion:** Respect user preferences in standard CSS:
   ```css
   @media (prefers-reduced-motion: reduce) {
     * { transition: none !important; animation: none !important; }
   }
   ```

See [examples/accessibility](../examples/accessibility/app.fastui) and [tests/browser/accessibility.spec.js](../tests/browser/accessibility.spec.js).

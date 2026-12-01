# Initial Rendering and Activation

## Static HTML

An `.fastui` file can be compiled into static HTML before WASM starts. The page must contain
`<!--fastui-static-->` where the generated content belongs.

Example:

```html
<main>
  <!--fastui-static-->
</main>
```

```text
<h1>Hello, FastUI</h1>
<p>Rendered before WASM starts.</p>
```

`fastui build` parses `app.fastui`, renders static elements and static attributes, escapes text and
attribute values, and inserts the result into `dist/index.html`. Dynamic expressions, properties,
events, conditionals, and components are not evaluated during static rendering.

## Activation

The prototype activation strategy is progressive enhancement:

1. Static HTML is available immediately.
2. `app.js` downloads and instantiates `app.wasm`.
3. WASM activation updates bindings or status outside the static shell.
4. WASM failure leaves the static content visible.

Activation must not replace or rebuild static nodes. DOM reconciliation and hydration binding
activation are implemented in later phases.

## Resource hints

The prototype adds no automatic `preload`, `modulepreload`, or `dns-prefetch` hints. The browser
should use ordinary script/module loading unless a measured workload proves a hint improves first
interactive behavior. Excessive resource hints can duplicate downloads or compete with the browser
critical path.

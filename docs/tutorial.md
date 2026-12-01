# 10-Minute Beginner Tutorial

## Goal

Go from an empty directory to a built, locally served FastUI application with static HTML, reactive state, conditionals, lists, forms, components, and optional PWA support.

## Prerequisites

- Rust 1.85+ and `wasm32-unknown-unknown` target installed (see [Installation](./installation.md)).

## Step 1 — Create and run a project

```powershell
cargo run -p fastui-cli -- new my-app
cargo run -p fastui-cli -- build my-app
cargo run -p fastui-cli -- dev my-app
```

**Expected result:** Open `http://127.0.0.1:4173`. `Hello, FastUI` appears immediately from static HTML, and `#status` updates to `WASM activated.` once `app.wasm` loads.

**Common error:** Running `fastui build` before installing `wasm32-unknown-unknown` fails with a missing target error. Run `rustup target add wasm32-unknown-unknown`.

## Step 2 — Edit static markup and inspect output

Edit `my-app/app.fastui`:

```text
<main>
  <h1>My First FastUI App</h1>
  <p>Visible before WASM loads.</p>
</main>
```

Validate and inspect the static output:

```powershell
cargo run -p fastui-cli -- parse my-app/app.fastui
cargo run -p fastui-cli -- emit-html my-app/app.fastui
```

## Step 3 — Add state and reactive bindings in Rust

In Rust code using `fastui-runtime`:

```rust
use fastui_runtime::{Effect, batch, derived, signal};

let count = signal(0);
let doubled = derived({
    let count = count.clone();
    move || count.get() * 2
});

let _effect = Effect::new(move || {
    println!("doubled: {}", doubled.get());
});

batch(|| {
    count.set(1);
    count.set(2);
});
```

**Explanation:** `signal(0)` stores state. `derived` recomputes only when `count` changes. `batch` runs the effect once at the end instead of twice.

## Step 4 — Conditionals, lists, forms, and components

In `.fastui` templates:

```text
<main>
  <Card title="Tasks">
    <form on:submit={add_task}>
      <label for="task">Task</label>
      <input id="task" type="text" required="true" />
      <button type="submit">Add</button>
    </form>
    {#if has_items}
      <ul>
        {#for item in items}
          <li>{item.title}</li>
        {/for}
      </ul>
    {/if}
  </Card>
</main>
```

**Expected result:** `fastui emit-html` renders the `<form>` and static labels immediately while omitting dynamic `{#if}` and `{#for}` blocks until runtime activation.

## Step 5 — Run complete runnable examples

Explore and build all included examples:

```powershell
node scripts/check-examples.js
```

See [examples/counter](../examples/counter/app.fastui), [examples/todo-list](../examples/todo-list/app.fastui), [examples/router-demo](../examples/router-demo/app.fastui), and [examples/pwa-offline](../examples/pwa-offline/fastui-pwa.json).

## Step 6 — Optional PWA and production build

Add `fastui-pwa.json` to enable manifest and Service Worker generation (see [PWA guide](./pwa.md)), or inspect minimal release sizes:

```powershell
cargo run -p fastui-cli -- size examples/hello-world
npm run size
```

## Next step

Read [Application guides](./guides.md) and the [API reference](./api-reference.md).

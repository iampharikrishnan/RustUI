# Application Guides

## Fetch data with loading and error states

Use `fastui_browser::fetch::Request` (backed by native `fetch` and `AbortController`):

```rust
use fastui_browser::fetch::Request;
use fastui_runtime::signal;

let state = signal(String::from("Loading..."));
let request = Request::new()?;
match request.text("/api/items").await {
    Ok(body) => state.set(body),
    Err(err) => state.set(format!("Error: {}", err.message())),
}
# Ok::<(), fastui_browser::BrowserError>(())
```

Call `request.abort()` when a route or component unmounts before the request resolves. See [examples/api-viewer](../examples/api-viewer/app.fastui).

## Forms and validation

Rely on native `<form>`, `<label>`, `required`, `type="email"`, `min`/`max`, and `reportValidity()` before writing JavaScript or Rust validation code. See [Forms](./forms.md) and [examples/form-validation](../examples/form-validation/app.fastui).

## Reusable components

Use `Component<P>` to group effects, child lifecycles, and explicit cleanup closures without creating a Virtual DOM tree. See [Components](./components.md) and [examples/multi-component](../examples/multi-component/app.fastui).

## Lists, filtering, and search

- Use `KeyedListBinding` when list items can be inserted, removed, or reordered while preserving DOM node identity.
- Keep filtering as a pure `derived(...)` computation over your source `Signal<Vec<T>>` and query `Signal<String>`.
- See [examples/todo-list](../examples/todo-list/app.fastui) and [examples/search-filter](../examples/search-filter/app.fastui).

## Modals and dialogs

Prefer the browser-native `<dialog>` element (`showModal()` / `close()`) with standard focus trapping, `::backdrop` CSS, and `Escape` handling provided by the browser.

## Styling with standard CSS

FastUI leaves CSS parsing, layout, paint, and compositing to the browser (`GOALS.md` G6). Link a normal stylesheet in `index.html`, toggle classes with `bind_class`, or update dynamic properties with `bind_style`.

## Lazy loading and browser storage

- Use `fastui_router::LazyRoute` to track `Pending`, `Loaded(T)`, and `Failed(String)` states for deferred route data or modules.
- Use `fastui_browser::fetch::storage` (`get`, `set`, `remove`) for thin `localStorage` access.

## Deployment

`fastui build` outputs static files into `dist/` (`index.html`, `app.js`, `app.wasm`, and optional PWA artifacts). Deploy `dist/` to any static host, CDN, or GitHub Pages. Ensure `.wasm` is served with `Content-Type: application/wasm` and extensionless SPA routes fall back to `index.html`.

# Optional Routing

The `fastui-router` crate is separate from core runtime and browser bindings.

## Match routes

```rust
use fastui_router::match_route;

let route = match_route("/users/:id", "/users/alice?tab=profile#details").unwrap();
assert_eq!(route.params["id"], "alice");
assert_eq!(route.query["tab"], "profile");
assert_eq!(route.hash, "details");
```

Supported patterns:

- Static segments
- `:parameter` segments
- `*` fallback route

## Browser navigation

```rust
use fastui_router::browser;

browser::push("/users/alice")?;
browser::replace("/users/bob")?;
browser::back()?;
browser::forward()?;
# Ok::<(), browser::RouterError>(())
```

Navigation uses native `History`, `Location`, and `popstate`. No framework history cache or browser
event infrastructure is added.

## Lifecycle

`PopStateListener::on` removes the native listener on drop. Route cleanup and rendering are owned
by the application/component lifecycle.

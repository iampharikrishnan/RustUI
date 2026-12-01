# Browser API Ergonomics

The optional `fastui-browser` crate wraps only native browser APIs. It is separate from core
FastUI runtime and adds no code to applications that do not depend on it.

## Fetch

```rust
use fastui_browser::fetch::Request;

# async fn example() -> Result<(), fastui_browser::BrowserError> {
let request = Request::new()?;
let text = request.text("https://example.com/data").await?;
request.abort();
# Ok(())
# }
```

Fetch uses the native Fetch API and an `AbortController`. HTTP non-success statuses are returned as
`BrowserError`; network and response text failures preserve browser error text.

## Timers

```rust
use fastui_browser::timer::{Interval, Timeout};

let timeout = Timeout::set(|| println!("done"), 100)?;
let interval = Interval::set(|| println!("tick"), 1000)?;
# Ok::<(), fastui_browser::BrowserError>(())
```

Dropping a timer handle clears the native timer.

## Storage

```rust
use fastui_browser::storage;

storage::set("theme", "dark")?;
let theme = storage::get("theme")?;
storage::remove("theme")?;
# Ok::<(), fastui_browser::BrowserError>(())
```

Storage failures are returned rather than converted into application cache behavior.

## Events

`fastui_browser::events::Listener` attaches a native listener and removes it on drop.

## Observers

`fastui_browser::observers` provides a minimal lifecycle handle for explicitly disconnectable
observers. Concrete observer setup should use the native `web-sys` API rather than a FastUI
cache or scheduler.

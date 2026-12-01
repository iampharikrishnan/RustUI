# Forms

FastUI leaves form controls and validation to native HTML and the browser.

## Controlled input

Use a native `<form>`, labels, and input elements:

```html
<form id="profile-form">
  <label for="name">Name</label>
  <input id="name" name="name" required>
  <button type="submit">Save</button>
</form>
```

Bind browser events through FastUI's native event binding or a thin browser listener:

```rust
use fastui_browser::events::Listener;
use wasm_bindgen::JsCast;

let form = web_sys::window()
    .and_then(|window| window.document())
    .and_then(|document| document.get_element_by_id("profile-form"))
    .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());

if let Some(form) = form {
    let _listener = Listener::on(
        form.into(),
        "submit",
        |event| event.prevent_default(),
    );
}
```

## Validation

Prefer native constraints before JavaScript:

- `required`
- `type="email"`
- `minlength` / `maxlength`
- `min` / `max`
- `pattern`

FastUI does not add a separate form schema or validation engine.

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, Node};

use fastui_runtime::dom::{KeyedListBinding, bind_text, create_element, create_text, document, set_attribute};
use fastui_runtime::{Effect, Signal, signal};

struct App {
    count: Signal<i32>,
    label: Signal<String>,
    items: Signal<Vec<(String, String)>>,
    _effects: Vec<Effect>,
    _keyed: Option<KeyedListBinding<String>>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn append(parent: &Node, child: &Node) {
    parent.append_child(child).expect("append_child");
}

#[wasm_bindgen(start)]
pub fn main() {
    let doc = document();
    let root = doc.get_element_by_id("app").expect("#app");

    let count = signal(0_i32);
    let label = signal(String::new());
    let items = signal(Vec::<(String, String)>::new());

    let mut effects = Vec::new();

    // counter
    let count_el = create_element("p");
    set_attribute(&count_el, "id", "count");
    let count_text = create_text("0");
    append(&count_el, &count_text);
    append(&root, &count_el);
    effects.push(bind_text(count_text, count.clone()));

    // label
    let label_el = create_element("p");
    set_attribute(&label_el, "id", "label");
    let label_text = create_text("");
    append(&label_el, &label_text);
    append(&root, &label_el);
    effects.push(bind_text(label_text, label.clone()));

    // keyed list
    let list = create_element("ul");
    set_attribute(&list, "id", "list");
    append(&root, &list);
    let keyed = KeyedListBinding::on(list, items.clone(), |key: &String, value: &String| {
        let li = create_element("li");
        set_attribute(&li, "data-key", key);
        li.set_text_content(Some(value));
        li.unchecked_into::<Node>()
    });

    APP.with(|app| {
        *app.borrow_mut() = Some(App {
            count,
            label,
            items,
            _effects: effects,
            _keyed: Some(keyed),
        });
    });
}

fn with_app<R>(f: impl FnOnce(&App) -> R) -> R {
    APP.with(|app| f(app.borrow().as_ref().expect("app")))
}

#[wasm_bindgen]
pub fn set_count(n: i32) {
    with_app(|app| app.count.set(n));
}

#[wasm_bindgen]
pub fn set_label(s: String) {
    with_app(|app| app.label.set(s));
}

#[wasm_bindgen]
pub fn keyed_insert(key: String, value: String) {
    with_app(|app| {
        app.items.update(|items| {
            if !items.iter().any(|(k, _)| k == &key) {
                items.push((key.clone(), value.clone()));
            }
        });
    });
}

#[wasm_bindgen]
pub fn keyed_reorder_reverse() {
    with_app(|app| app.items.update(|items| items.reverse()));
}

#[allow(dead_code)]
fn _unused(_e: Element) {}

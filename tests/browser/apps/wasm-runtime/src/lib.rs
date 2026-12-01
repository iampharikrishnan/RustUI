#![cfg(target_arch = "wasm32")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fastui_runtime::dom::{
    ConditionalBinding, EventBinding, KeyedListBinding, bind_attribute, bind_class, bind_style,
    bind_text, create_element, create_text, document, set_attribute,
};
use fastui_runtime::{Effect, Signal, batch, signal};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, EventTarget, HtmlElement, Node, Text};

struct App {
    count: Signal<i32>,
    enabled: Signal<bool>,
    label: Signal<String>,
    style_value: Signal<String>,
    items: Signal<Vec<(String, String)>>,
    bench: Signal<i32>,
    _effects: Vec<Effect>,
    _events: Vec<EventBinding>,
    _conditional: Option<ConditionalBinding>,
    _keyed: Option<KeyedListBinding<String>>,
    _router_listener: Option<fastui_router::browser::PopStateListener>,
    _worker: Option<fastui_worker::browser::WorkerHandle>,
    _observer: Option<fastui_browser::fetch::events::observers::ObserverHandle>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static BENCH_RUNS: Cell<u32> = const { Cell::new(0) };
}

fn with_app<R>(operation: impl FnOnce(&mut App) -> R) -> R {
    APP.with(|app| {
        let mut app = app.borrow_mut();
        let app = app.as_mut().expect("app not initialized");
        operation(app)
    })
}

fn append(parent: &Node, child: &Node) {
    parent.append_child(child).expect("append_child");
}

fn text_el(tag: &str, id: &str) -> (Element, Text) {
    let element = create_element(tag);
    set_attribute(&element, "id", id);
    let text = create_text("");
    append(&element, &text);
    (element, text)
}

#[wasm_bindgen(start)]
pub fn main() {
    let doc = document();
    let root = doc.get_element_by_id("app").expect("#app");

    let mut effects = Vec::new();
    let mut events = Vec::new();

    // --- Reactive scalar + DOM bindings -------------------------------------
    let count = signal(0_i32);
    let enabled = signal(false);
    let label = signal("hello".to_owned());
    let style_value = signal("rgb(0, 0, 0)".to_owned());
    let items = signal(Vec::<(String, String)>::new());
    let bench = signal(0_i32);

    let heading = create_element("h1");
    heading.set_text_content(Some("FastUI wasm runtime"));
    append(&root, &heading);

    // count text
    let (count_p, count_text) = text_el("p", "count-value");
    set_attribute(&count_p, "data-testid", "count");
    append(&root, &count_p);
    effects.push(bind_text(count_text, count.clone()));

    // buttons
    let inc = create_element("button");
    set_attribute(&inc, "id", "inc");
    inc.set_text_content(Some("+"));
    append(&root, &inc);
    let dec = create_element("button");
    set_attribute(&dec, "id", "dec");
    dec.set_text_content(Some("-"));
    append(&root, &dec);

    let count_inc = count.clone();
    events.push(EventBinding::on(inc.unchecked_into::<EventTarget>(), "click", move |_e| {
        count_inc.set(count_inc.get() + 1);
    }));
    let count_dec = count.clone();
    events.push(EventBinding::on(dec.unchecked_into::<EventTarget>(), "click", move |_e| {
        count_dec.set(count_dec.get() - 1);
    }));

    // class binding
    let class_target = create_element("div");
    set_attribute(&class_target, "id", "class-target");
    class_target.set_text_content(Some("class target"));
    append(&root, &class_target);
    effects.push(bind_class(class_target.clone(), "active".to_owned(), enabled.clone()));

    // style binding
    let style_target = create_element("div");
    set_attribute(&style_target, "id", "style-target");
    style_target.set_text_content(Some("style target"));
    append(&root, &style_target);
    let style_html: HtmlElement = style_target.clone().unchecked_into();
    effects.push(bind_style(style_html, "color".to_owned(), style_value.clone()));

    // attribute binding
    let attr_target = create_element("span");
    set_attribute(&attr_target, "id", "attr-target");
    attr_target.set_text_content(Some("attr target"));
    append(&root, &attr_target);
    effects.push(bind_attribute(attr_target.clone(), "data-label".to_owned(), label.clone()));

    // toggle button
    let toggle = create_element("button");
    set_attribute(&toggle, "id", "toggle");
    toggle.set_text_content(Some("toggle"));
    append(&root, &toggle);
    let enabled_toggle = enabled.clone();
    events.push(EventBinding::on(toggle.unchecked_into::<EventTarget>(), "click", move |_e| {
        enabled_toggle.set(!enabled_toggle.get());
    }));

    // --- Conditional region -------------------------------------------------
    let conditional_parent = create_element("div");
    set_attribute(&conditional_parent, "id", "conditional-parent");
    append(&root, &conditional_parent);
    let anchor = doc.create_comment("if").unchecked_into::<Node>();
    append(&conditional_parent, &anchor);
    let content = create_element("span");
    set_attribute(&content, "id", "conditional-content");
    content.set_text_content(Some("visible"));
    let conditional = ConditionalBinding::on(
        conditional_parent.unchecked_into::<Node>(),
        anchor,
        content.unchecked_into::<Node>(),
        enabled.clone(),
    );

    // --- Keyed list ---------------------------------------------------------
    let keyed_parent = create_element("ul");
    set_attribute(&keyed_parent, "id", "keyed-list");
    append(&root, &keyed_parent);
    let keyed = KeyedListBinding::on(
        keyed_parent.clone(),
        items.clone(),
        |key: &String, value: &String| {
            let li = create_element("li");
            set_attribute(&li, "data-key", key);
            li.set_text_content(Some(value));
            li.unchecked_into::<Node>()
        },
    );

    // --- Router region ------------------------------------------------------
    let route_el = create_element("p");
    set_attribute(&route_el, "id", "route");
    append(&root, &route_el);
    let route_el_for_effect = route_el.clone();
    effects.push(Effect::new(move || {
        let location = fastui_router::browser::current_location().unwrap_or_default();
        route_el_for_effect.set_text_content(Some(&location));
    }));

    // --- Worker result region ----------------------------------------------
    let worker_el = create_element("p");
    set_attribute(&worker_el, "id", "worker-result");
    append(&root, &worker_el);

    // --- Fetch result region -----------------------------------------------
    let fetch_el = create_element("p");
    set_attribute(&fetch_el, "id", "fetch-result");
    append(&root, &fetch_el);

    // --- Bench output -------------------------------------------------------
    let bench_el = create_element("p");
    set_attribute(&bench_el, "id", "bench-out");
    append(&root, &bench_el);
    let bench_text = create_text("");
    append(&bench_el, &bench_text);
    effects.push(bind_text(bench_text, bench.clone()));

    // bench effect counts runs
    let bench_effect_source = bench.clone();
    effects.push(Effect::new(move || {
        let _ = bench_effect_source.get();
        BENCH_RUNS.with(|cell| cell.set(cell.get() + 1));
    }));

    // router popstate listener
    let router_listener = fastui_router::browser::PopStateListener::on(move |_loc| {
        // re-render route on popstate via the route effect reading current location
        let el = document().get_element_by_id("route");
        if let Some(el) = el {
            if let Ok(location) = fastui_router::browser::current_location() {
                el.set_text_content(Some(&location));
            }
        }
    })
    .ok();

    // activation marker
    let status = create_element("p");
    set_attribute(&status, "id", "wasm-status");
    status.set_text_content(Some("wasm-runtime-ready"));
    append(&root, &status);

    APP.with(|app| {
        *app.borrow_mut() = Some(App {
            count,
            enabled,
            label,
            style_value,
            items,
            bench,
            _effects: effects,
            _events: events,
            _conditional: Some(conditional),
            _keyed: Some(keyed),
            _router_listener: router_listener,
            _worker: None,
            _observer: None,
        });
    });
}

// ---------------------------------------------------------------------------
// Reactive scalar controls
// ---------------------------------------------------------------------------

#[wasm_bindgen]
pub fn set_count(value: i32) {
    with_app(|app| app.count.set(value));
}

#[wasm_bindgen]
pub fn get_count() -> i32 {
    with_app(|app| app.count.get())
}

#[wasm_bindgen]
pub fn set_enabled(value: bool) {
    with_app(|app| app.enabled.set(value));
}

#[wasm_bindgen]
pub fn set_label(value: String) {
    with_app(|app| app.label.set(value));
}

#[wasm_bindgen]
pub fn set_style_value(value: String) {
    with_app(|app| app.style_value.set(value));
}

// ---------------------------------------------------------------------------
// Keyed list controls (keyed-node identity verified from JS)
// ---------------------------------------------------------------------------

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
pub fn keyed_remove(key: String) {
    with_app(|app| {
        app.items.update(|items| items.retain(|(k, _)| k != &key));
    });
}

#[wasm_bindgen]
pub fn keyed_reorder_reverse() {
    with_app(|app| app.items.update(|items| items.reverse()));
}

#[wasm_bindgen]
pub fn keyed_clear() {
    with_app(|app| app.items.set(Vec::new()));
}

#[wasm_bindgen]
pub fn keyed_count() -> usize {
    with_app(|app| app.items.get().len())
}

// ---------------------------------------------------------------------------
// Browser-side batching vs direct FastUI runtime updates (Phase 6)
// ---------------------------------------------------------------------------

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

fn run_updates(n: i32, batched: bool) -> String {
    BENCH_RUNS.with(|cell| cell.set(0));
    with_app(|app| app.bench.set(0));
    let baseline_runs = BENCH_RUNS.with(|cell| cell.get());

    let start = now_ms();
    if batched {
        with_app(|app| {
            batch(|| {
                for i in 1..=n {
                    app.bench.set(i);
                }
            });
        });
    } else {
        with_app(|app| {
            for i in 1..=n {
                app.bench.set(i);
            }
        });
    }
    let elapsed = now_ms() - start;

    // exclude baseline runs before measurement
    let total_runs = BENCH_RUNS.with(|cell| cell.get());
    let measured_runs = total_runs.saturating_sub(baseline_runs);
    let final_value = with_app(|app| app.bench.get());

    format!(
        "{{\"mode\":\"{}\",\"n\":{},\"effectRuns\":{},\"elapsedMs\":{:.4},\"finalValue\":{}}}",
        if batched { "batch" } else { "direct" },
        n,
        measured_runs,
        elapsed,
        final_value
    )
}

#[wasm_bindgen]
pub fn bench_direct(n: i32) -> String {
    run_updates(n, false)
}

#[wasm_bindgen]
pub fn bench_batch(n: i32) -> String {
    run_updates(n, true)
}

// ---------------------------------------------------------------------------
// fastui-browser wasm wrappers (Phase 9 + fetch/observer/event cleanup)
// ---------------------------------------------------------------------------

#[wasm_bindgen]
pub async fn fetch_ok(url: String) -> Result<String, JsValue> {
    let request = fastui_browser::fetch::Request::new().map_err(|e| JsValue::from_str(e.message()))?;
    request
        .text(&url)
        .await
        .map_err(|e| JsValue::from_str(e.message()))
}

#[wasm_bindgen]
pub async fn fetch_error(url: String) -> Result<String, JsValue> {
    // HTTP error path through the fastui-browser wrapper.
    let request = fastui_browser::fetch::Request::new().map_err(|e| JsValue::from_str(e.message()))?;
    match request.text(&url).await {
        Ok(text) => Ok(format!("unexpected-ok:{text}")),
        Err(e) => Err(JsValue::from_str(e.message())),
    }
}

#[wasm_bindgen]
pub async fn fetch_abort(url: String) -> Result<String, JsValue> {
    let request = fastui_browser::fetch::Request::new().map_err(|e| JsValue::from_str(e.message()))?;
    request.abort(); // abort before issuing
    match request.text(&url).await {
        Ok(text) => Ok(format!("unexpected-ok:{text}")),
        Err(e) => Err(JsValue::from_str(e.message())),
    }
}

#[wasm_bindgen]
pub async fn fetch_report(url: String) -> String {
    let ok = fetch_ok(url.clone()).await;
    let err = fetch_error(format!("{url}__missing__")).await;
    let aborted = fetch_abort(url.clone()).await;
    let ok_s = ok.unwrap_or_else(|e| format!("ERR:{}", e.as_string().unwrap_or_default()));
    let err_s = match err {
        Ok(_) => "unexpected-ok".to_owned(),
        Err(e) => e.as_string().unwrap_or_else(|| "error".to_owned()),
    };
    let aborted_s = match aborted {
        Ok(_) => "unexpected-ok".to_owned(),
        Err(e) => e.as_string().unwrap_or_else(|| "aborted".to_owned()),
    };
    format!(
        "{{\"ok\":{},\"error\":{},\"aborted\":{}}}",
        json_str(&ok_s),
        json_str(&err_s),
        json_str(&aborted_s)
    )
}

fn json_str(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Event listener cleanup through fastui-browser `events::Listener`.
#[wasm_bindgen]
pub fn event_cleanup() -> u32 {
    let doc = document();
    let button = create_element("button");
    let button_node: Node = button.clone().unchecked_into();
    append(&doc.body().expect("body"), &button_node);

    let calls = Rc::new(Cell::new(0_u32));
    let calls_cb = Rc::clone(&calls);

    let target: EventTarget = button.clone().unchecked_into();
    let listener = fastui_browser::fetch::events::Listener::on(
        target.clone(),
        "click",
        move |_e: Event| {
            calls_cb.set(calls_cb.get() + 1);
        },
    )
    .expect("listener");

    // simulate a click while listener is attached
    let evt = web_sys::Event::new("click").expect("event");
    let _ = target.dispatch_event(&evt);
    let during = calls.get();

    drop(listener); // Drop removes the event listener

    let evt2 = web_sys::Event::new("click").expect("event");
    let _ = target.dispatch_event(&evt2);
    let after = calls.get();

    button.remove();
    // return packed counts: during + after*1000
    during + after * 1000
}

/// Observer cleanup through fastui-browser `events::observers`.
#[wasm_bindgen]
pub async fn observer_cleanup() -> u32 {
    let doc = document();
    let host = create_element("div");
    let host_node: Node = host.clone().unchecked_into();
    append(&doc.body().expect("body"), &host_node);

    let calls = Rc::new(Cell::new(0_u32));
    let calls_cb = Rc::clone(&calls);

    let mut handle = fastui_browser::fetch::events::observers::mutation(
        &host_node,
        move |_records, _observer| {
            calls_cb.set(calls_cb.get() + 1);
        },
    );

    // first mutation
    append(&host_node, &create_text("first").unchecked_into::<Node>());
    yield_microtask().await; // MutationObserver callbacks run on a microtask
    let during = calls.get();

    handle.disconnect(); // stop future notifications

    append(&host_node, &create_text("second").unchecked_into::<Node>());
    yield_microtask().await;
    let after = calls.get();

    host.remove();
    during + after * 1000
}

async fn yield_microtask() {
    let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::UNDEFINED)).await;
}

// ---------------------------------------------------------------------------
// fastui-browser storage + timer wrappers
// ---------------------------------------------------------------------------

#[wasm_bindgen]
pub fn storage_roundtrip() -> Result<String, JsValue> {
    let key = "fastui-wasm-runtime-test";
    fastui_browser::fetch::storage::set(key, "stored").map_err(|e| JsValue::from_str(e.message()))?;
    let value = fastui_browser::fetch::storage::get(key).map_err(|e| JsValue::from_str(e.message()))?;
    fastui_browser::fetch::storage::remove(key).map_err(|e| JsValue::from_str(e.message()))?;
    Ok(value.unwrap_or_default())
}

// ---------------------------------------------------------------------------
// fastui-router wasm wrapper (Phase 10)
// ---------------------------------------------------------------------------

#[wasm_bindgen]
pub fn router_current() -> String {
    fastui_router::browser::current_location().unwrap_or_default()
}

#[wasm_bindgen]
pub fn router_push(path: String) {
    let _ = fastui_router::browser::push(&path);
    render_route();
}

#[wasm_bindgen]
pub fn router_replace(path: String) {
    let _ = fastui_router::browser::replace(&path);
    render_route();
}

#[wasm_bindgen]
pub fn router_back() {
    let _ = fastui_router::browser::back();
}

#[wasm_bindgen]
pub fn router_match(pattern: String, location: String) -> String {
    match fastui_router::match_route(&pattern, &location) {
        Some(m) => {
            let params: Vec<String> = m
                .params
                .iter()
                .map(|(k, v)| format!("{}:{}", json_str(k), json_str(v)))
                .collect();
            format!(
                "{{\"matched\":true,\"params\":{{{}}},\"hash\":{}}}",
                params.join(","),
                json_str(&m.hash)
            )
        }
        None => "{\"matched\":false}".to_owned(),
    }
}

fn render_route() {
    if let Some(el) = document().get_element_by_id("route") {
        if let Ok(location) = fastui_router::browser::current_location() {
            el.set_text_content(Some(&location));
        }
    }
}

// ---------------------------------------------------------------------------
// fastui-worker wasm wrapper (Phase 11)
// ---------------------------------------------------------------------------

#[wasm_bindgen]
pub fn worker_roundtrip(payload: String) -> Result<(), JsValue> {
    // Build + validate a fastui-worker request value.
    let request = fastui_worker::WorkerRequest::new(1, payload.clone());
    request.validate().map_err(|e| JsValue::from_str(&e))?;

    let worker_el = document().get_element_by_id("worker-result");
    let request_kind = "echo";

    // construct JsValue message for the worker
    let message = js_sys::Object::new();
    js_sys::Reflect::set(&message, &JsValue::from_str("kind"), &JsValue::from_str(request_kind))
        .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
    js_sys::Reflect::set(&message, &JsValue::from_str("id"), &JsValue::from_f64(request.id as f64))
        .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
    js_sys::Reflect::set(&message, &JsValue::from_str("payload"), &JsValue::from_str(&request.payload))
        .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;

    let on_message = move |event: web_sys::MessageEvent| {
        let data = event.data();
        let payload = js_sys::Reflect::get(&data, &JsValue::from_str("payload"))
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        let id = js_sys::Reflect::get(&data, &JsValue::from_str("id"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as u64;
        // correlate with fastui-worker result type
        let result = fastui_worker::WorkerResult::success(id, payload.clone());
        let out = match result {
            fastui_worker::WorkerResult::Response { payload, .. } => payload,
            fastui_worker::WorkerResult::Error { message, .. } => message,
        };
        if let Some(el) = document().get_element_by_id("worker-result") {
            el.set_text_content(Some(&out));
        }
    };

    let on_error = move |_event: web_sys::ErrorEvent| {
        if let Some(el) = document().get_element_by_id("worker-result") {
            el.set_text_content(Some("worker-error"));
        }
    };

    let _ = worker_el; // result written in callback
    let handle = fastui_worker::browser::WorkerHandle::spawn("/worker.js", on_message, on_error)
        .map_err(|e| JsValue::from_str(e.message()))?;
    handle.post(&message).map_err(|e| JsValue::from_str(e.message()))?;

    // store handle so it isn't dropped/terminated immediately
    with_app(|app| app._worker = Some(handle));
    Ok(())
}



#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

#[derive(Debug)]
pub struct BrowserError {
    message: String,
}

impl BrowserError {
    fn from_js(error: JsValue) -> Self {
        Self {
            message: error
                .as_string()
                .or_else(|| {
                    js_sys::JSON::stringify(&error)
                        .ok()
                        .and_then(|value| value.as_string())
                })
                .unwrap_or_else(|| "unknown browser API error".to_owned()),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for BrowserError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for BrowserError {}

pub mod fetch {
    use super::*;
    use web_sys::{AbortController, RequestInit, Response};

    pub struct Request {
        controller: AbortController,
    }

    pub mod timer {
        use super::{BrowserError, Closure, JsValue};
        use wasm_bindgen::JsCast;

        pub struct Timeout {
            handle: i32,
        }

        impl Timeout {
            pub fn set(
                callback: impl FnOnce() + 'static,
                milliseconds: i32,
            ) -> Result<Self, BrowserError> {
                let closure = Closure::once(callback);
                let handle = web_sys::window()
                    .ok_or_else(|| BrowserError::from_js(JsValue::from_str("window unavailable")))?
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        closure.as_ref().unchecked_ref(),
                        milliseconds,
                    )
                    .map_err(BrowserError::from_js)?;
                closure.forget();
                Ok(Self { handle })
            }
        }

        impl Drop for Timeout {
            fn drop(&mut self) {
                if let Some(window) = web_sys::window() {
                    window.clear_timeout_with_handle(self.handle);
                }
            }
        }

        pub struct Interval {
            handle: i32,
        }

        impl Interval {
            pub fn set(
                callback: impl FnMut() + 'static,
                milliseconds: i32,
            ) -> Result<Self, BrowserError> {
                let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut()>);
                let handle = web_sys::window()
                    .ok_or_else(|| BrowserError::from_js(JsValue::from_str("window unavailable")))?
                    .set_interval_with_callback_and_timeout_and_arguments_0(
                        closure.as_ref().unchecked_ref(),
                        milliseconds,
                    )
                    .map_err(BrowserError::from_js)?;
                closure.forget();
                Ok(Self { handle })
            }
        }

        impl Drop for Interval {
            fn drop(&mut self) {
                if let Some(window) = web_sys::window() {
                    window.clear_interval_with_handle(self.handle);
                }
            }
        }
    }

    pub mod storage {
        use super::{BrowserError, JsValue};

        pub fn local() -> Result<web_sys::Storage, BrowserError> {
            web_sys::window()
                .ok_or_else(|| BrowserError::from_js(JsValue::from_str("window unavailable")))?
                .local_storage()
                .map_err(BrowserError::from_js)?
                .ok_or_else(|| {
                    BrowserError::from_js(JsValue::from_str("local storage unavailable"))
                })
        }

        pub fn get(key: &str) -> Result<Option<String>, BrowserError> {
            local()?.get_item(key).map_err(BrowserError::from_js)
        }

        pub fn set(key: &str, value: &str) -> Result<(), BrowserError> {
            local()?.set_item(key, value).map_err(BrowserError::from_js)
        }

        pub fn remove(key: &str) -> Result<(), BrowserError> {
            local()?.remove_item(key).map_err(BrowserError::from_js)
        }
    }

    pub mod events {
        use super::*;
        use web_sys::{Event, EventTarget};

        pub struct Listener {
            target: EventTarget,
            name: String,
            closure: Closure<dyn FnMut(Event)>,
        }

        pub mod observers {
            pub struct ObserverHandle {
                disconnect: Box<dyn Fn()>,
            }

            impl ObserverHandle {
                pub fn disconnect(&mut self) {
                    (self.disconnect)();
                }
            }

            impl Drop for ObserverHandle {
                fn drop(&mut self) {
                    (self.disconnect)();
                }
            }

            pub fn disconnectable(disconnect: impl Fn() + 'static) -> ObserverHandle {
                ObserverHandle {
                    disconnect: Box::new(disconnect),
                }
            }

            /// Register a `MutationObserver` on `target` watching child-list
            /// changes. The returned handle disconnects on `disconnect()` or drop.
            pub fn mutation(
                target: &web_sys::Node,
                callback: impl FnMut(Vec<web_sys::MutationRecord>, web_sys::MutationObserver) + 'static,
            ) -> ObserverHandle {
                use wasm_bindgen::JsCast;
                use wasm_bindgen::closure::Closure;

                let closure = Closure::wrap(Box::new(callback)
                    as Box<dyn FnMut(Vec<web_sys::MutationRecord>, web_sys::MutationObserver)>);
                let observer = web_sys::MutationObserver::new(closure.as_ref().unchecked_ref())
                    .expect("MutationObserver::new should succeed");
                let options = web_sys::MutationObserverInit::new();
                options.set_child_list(true);
                observer
                    .observe_with_options(target, &options)
                    .expect("MutationObserver::observe should succeed");
                // The closure must outlive the observer; disconnection stops callbacks.
                closure.forget();
                let observer_for_disconnect = observer.clone();
                ObserverHandle {
                    disconnect: Box::new(move || observer_for_disconnect.disconnect()),
                }
            }
        }

        impl Listener {
            pub fn on(
                target: EventTarget,
                name: impl Into<String>,
                callback: impl FnMut(Event) + 'static,
            ) -> Result<Self, BrowserError> {
                let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
                let name = name.into();
                target
                    .add_event_listener_with_callback(&name, closure.as_ref().unchecked_ref())
                    .map_err(BrowserError::from_js)?;
                Ok(Self {
                    target,
                    name,
                    closure,
                })
            }
        }

        impl Drop for Listener {
            fn drop(&mut self) {
                let _ = self.target.remove_event_listener_with_callback(
                    &self.name,
                    self.closure.as_ref().unchecked_ref(),
                );
            }
        }
    }

    impl Request {
        pub fn new() -> Result<Self, BrowserError> {
            Ok(Self {
                controller: AbortController::new().map_err(BrowserError::from_js)?,
            })
        }

        pub fn abort(&self) {
            self.controller.abort();
        }

        pub fn signal(&self) -> web_sys::AbortSignal {
            self.controller.signal()
        }

        pub async fn text(&self, url: &str) -> Result<String, BrowserError> {
            let init = RequestInit::new();
            init.set_signal(Some(&self.controller.signal()));
            let promise = web_sys::window()
                .ok_or_else(|| BrowserError::from_js(JsValue::from_str("window unavailable")))?
                .fetch_with_str_and_init(url, &init);
            let response = wasm_bindgen_futures::JsFuture::from(promise)
                .await
                .map_err(BrowserError::from_js)?;
            let response: Response = response.dyn_into().map_err(BrowserError::from_js)?;
            if !response.ok() {
                return Err(BrowserError::from_js(JsValue::from_str(&format!(
                    "HTTP status {}",
                    response.status()
                ))));
            }
            let promise = response.text().map_err(BrowserError::from_js)?;
            let text = wasm_bindgen_futures::JsFuture::from(promise)
                .await
                .map_err(BrowserError::from_js)?;
            text.as_string().ok_or_else(|| {
                BrowserError::from_js(JsValue::from_str("response text unavailable"))
            })
        }
    }

    impl Default for Request {
        fn default() -> Self {
            Self::new().expect("AbortController should be available")
        }
    }
}

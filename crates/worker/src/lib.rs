#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerRequest {
    pub id: u64,
    pub payload: String,
}

impl WorkerRequest {
    pub fn new(id: u64, payload: impl Into<String>) -> Self {
        Self {
            id,
            payload: payload.into(),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.payload.is_empty() {
            Err("worker payload cannot be empty".to_owned())
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkerResult {
    Response { id: u64, payload: String },
    Error { id: Option<u64>, message: String },
}

impl WorkerResult {
    pub fn success(id: u64, payload: impl Into<String>) -> Self {
        Self::Response {
            id,
            payload: payload.into(),
        }
    }

    pub fn failure(id: Option<u64>, message: impl Into<String>) -> Self {
        Self::Error {
            id,
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_requires_payload() {
        assert_eq!(
            WorkerRequest::new(1, "").validate(),
            Err("worker payload cannot be empty".to_owned())
        );
        assert!(WorkerRequest::new(1, "work").validate().is_ok());
    }

    #[test]
    fn result_correlates_response_id() {
        let result = WorkerResult::success(42, "done");
        assert_eq!(
            result,
            WorkerResult::Response {
                id: 42,
                payload: "done".to_owned()
            }
        );
    }

    #[test]
    fn error_result_supports_uncorrelated_errors() {
        assert_eq!(
            WorkerResult::failure(None, "startup failed"),
            WorkerResult::Error {
                id: None,
                message: "startup failed".to_owned()
            }
        );
    }
}

#[cfg(target_arch = "wasm32")]
pub mod browser {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;
    use web_sys::{ErrorEvent, MessageEvent, Worker};

    #[derive(Debug)]
    pub struct WorkerError {
        message: String,
    }

    impl WorkerError {
        fn from_js(error: JsValue) -> Self {
            Self {
                message: error
                    .as_string()
                    .unwrap_or_else(|| "worker API error".to_owned()),
            }
        }

        pub fn message(&self) -> &str {
            &self.message
        }
    }

    impl std::fmt::Display for WorkerError {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(&self.message)
        }
    }

    pub struct WorkerHandle {
        worker: Worker,
        message_closure: Option<Closure<dyn FnMut(MessageEvent)>>,
        error_closure: Option<Closure<dyn FnMut(ErrorEvent)>>,
    }

    impl WorkerHandle {
        pub fn spawn(
            url: &str,
            on_message: impl FnMut(MessageEvent) + 'static,
            on_error: impl FnMut(ErrorEvent) + 'static,
        ) -> Result<Self, WorkerError> {
            let worker = Worker::new(url).map_err(WorkerError::from_js)?;
            let message_closure =
                Closure::wrap(Box::new(on_message) as Box<dyn FnMut(MessageEvent)>);
            let error_closure = Closure::wrap(Box::new(on_error) as Box<dyn FnMut(ErrorEvent)>);
            worker
                .add_event_listener_with_callback(
                    "message",
                    message_closure.as_ref().unchecked_ref(),
                )
                .map_err(WorkerError::from_js)?;
            worker
                .add_event_listener_with_callback("error", error_closure.as_ref().unchecked_ref())
                .map_err(WorkerError::from_js)?;
            Ok(Self {
                worker,
                message_closure: Some(message_closure),
                error_closure: Some(error_closure),
            })
        }

        pub fn post(&self, message: &JsValue) -> Result<(), WorkerError> {
            self.worker
                .post_message(message)
                .map_err(WorkerError::from_js)
        }

        pub fn post_with_transfer(
            &self,
            message: &JsValue,
            transfer: &js_sys::Array,
        ) -> Result<(), WorkerError> {
            self.worker
                .post_message_with_transfer(message, transfer)
                .map_err(WorkerError::from_js)
        }

        pub fn terminate(&self) {
            self.worker.terminate();
        }
    }

    impl Drop for WorkerHandle {
        fn drop(&mut self) {
            if let Some(closure) = self.message_closure.take() {
                let _ = self.worker.remove_event_listener_with_callback(
                    "message",
                    closure.as_ref().unchecked_ref(),
                );
            }
            if let Some(closure) = self.error_closure.take() {
                let _ = self
                    .worker
                    .remove_event_listener_with_callback("error", closure.as_ref().unchecked_ref());
            }
            self.worker.terminate();
        }
    }
}

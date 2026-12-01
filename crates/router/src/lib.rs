use std::collections::HashMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteMatch {
    pub params: HashMap<String, String>,
    pub query: HashMap<String, String>,
    pub hash: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LazyRoute<T> {
    pub state: LazyRouteState<T>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LazyRouteState<T> {
    Pending,
    Loaded(T),
    Failed(String),
}

impl<T> LazyRoute<T> {
    pub fn new() -> Self {
        Self {
            state: LazyRouteState::Pending,
        }
    }

    pub fn load(&mut self, loader: impl FnOnce() -> Result<T, String>) {
        self.state = match loader() {
            Ok(value) => LazyRouteState::Loaded(value),
            Err(error) => LazyRouteState::Failed(error),
        };
    }

    pub fn reset(&mut self) {
        self.state = LazyRouteState::Pending;
    }

    pub fn is_pending(&self) -> bool {
        matches!(self.state, LazyRouteState::Pending)
    }
}

impl<T> Default for LazyRoute<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn split_location(location: &str) -> (String, HashMap<String, String>, String) {
    let (before_hash, hash) = location
        .split_once('#')
        .map_or((location, ""), |(p, h)| (p, h));
    let (path, query) = before_hash
        .split_once('?')
        .map_or((before_hash, ""), |(p, q)| (p, q));
    (path.to_owned(), parse_query(query), hash.to_owned())
}

pub fn parse_query(query: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for pair in query.split('&').filter(|part| !part.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        values.insert(decode_segment(key), decode_segment(value));
    }
    values
}

pub fn decode_segment(value: &str) -> String {
    let mut decoded = String::new();
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'+' {
            decoded.push(' ');
            index += 1;
        } else if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            decoded.push(char::from(high * 16 + low));
            index += 3;
        } else {
            decoded.push(bytes[index] as char);
            index += 1;
        }
    }
    decoded
}

fn hex_value(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

pub fn match_route(pattern: &str, location: &str) -> Option<RouteMatch> {
    let (path, query, hash) = split_location(location);
    let pattern_segments: Vec<_> = pattern
        .trim_matches('/')
        .split('/')
        .filter(|v| !v.is_empty())
        .collect();
    let path_segments: Vec<_> = path
        .trim_matches('/')
        .split('/')
        .filter(|v| !v.is_empty())
        .collect();

    if pattern == "*" {
        return Some(RouteMatch {
            params: HashMap::new(),
            query,
            hash,
        });
    }
    if pattern_segments.len() != path_segments.len() {
        return None;
    }

    let mut params = HashMap::new();
    for (pattern_segment, path_segment) in pattern_segments.iter().zip(path_segments.iter()) {
        if let Some(name) = pattern_segment.strip_prefix(':') {
            if name.is_empty() {
                return None;
            }
            params.insert(name.to_owned(), decode_segment(path_segment));
        } else if *pattern_segment != *path_segment {
            return None;
        }
    }
    Some(RouteMatch {
        params,
        query,
        hash,
    })
}

#[cfg(target_arch = "wasm32")]
pub mod browser {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;
    use web_sys::{Event, History};

    #[derive(Debug)]
    pub struct RouterError {
        message: String,
    }

    impl RouterError {
        fn from_js(error: JsValue) -> Self {
            Self {
                message: error
                    .as_string()
                    .unwrap_or_else(|| "browser navigation error".to_owned()),
            }
        }

        pub fn message(&self) -> &str {
            &self.message
        }
    }

    pub fn current_location() -> Result<String, RouterError> {
        let window = web_sys::window()
            .ok_or_else(|| RouterError::from_js(JsValue::from_str("window unavailable")))?;
        let location = window.location();
        let pathname = location.pathname().map_err(RouterError::from_js)?;
        let search = location.search().map_err(RouterError::from_js)?;
        let hash = location.hash().map_err(RouterError::from_js)?;
        Ok(format!("{pathname}{search}{hash}"))
    }

    pub fn history() -> Result<History, RouterError> {
        web_sys::window()
            .ok_or_else(|| RouterError::from_js(JsValue::from_str("window unavailable")))?
            .history()
            .map_err(RouterError::from_js)
    }

    pub fn push(path: &str) -> Result<(), RouterError> {
        history()?
            .push_state_with_url(&JsValue::NULL, "", Some(path))
            .map_err(RouterError::from_js)
    }

    pub fn replace(path: &str) -> Result<(), RouterError> {
        history()?
            .replace_state_with_url(&JsValue::NULL, "", Some(path))
            .map_err(RouterError::from_js)
    }

    pub fn back() -> Result<(), RouterError> {
        history()?.back().map_err(RouterError::from_js)
    }

    pub fn forward() -> Result<(), RouterError> {
        history()?.forward().map_err(RouterError::from_js)
    }

    pub struct PopStateListener {
        closure: Closure<dyn FnMut(Event)>,
    }

    impl PopStateListener {
        pub fn on(callback: impl FnMut(String) + 'static) -> Result<Self, RouterError> {
            let window = web_sys::window()
                .ok_or_else(|| RouterError::from_js(JsValue::from_str("window unavailable")))?;
            let mut callback = callback;
            let closure = Closure::wrap(Box::new(move |_event: Event| {
                if let Ok(location) = current_location() {
                    callback(location);
                }
            }) as Box<dyn FnMut(Event)>);
            window
                .add_event_listener_with_callback("popstate", closure.as_ref().unchecked_ref())
                .map_err(RouterError::from_js)?;
            Ok(Self { closure })
        }
    }

    impl Drop for PopStateListener {
        fn drop(&mut self) {
            if let Some(window) = web_sys::window() {
                let _ = window.remove_event_listener_with_callback(
                    "popstate",
                    self.closure.as_ref().unchecked_ref(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_route_boundary_loads_and_resets() {
        let mut route = LazyRoute::<&str>::new();
        assert!(route.is_pending());
        route.load(|| Ok("users"));
        assert_eq!(route.state, LazyRouteState::Loaded("users"));
        route.reset();
        assert!(route.is_pending());
    }

    #[test]
    fn lazy_route_boundary_preserves_failure() {
        let mut route = LazyRoute::<&str>::new();
        route.load(|| Err("failed to load".to_owned()));
        assert_eq!(
            route.state,
            LazyRouteState::Failed("failed to load".to_owned())
        );
    }

    #[test]
    fn matches_static_route_and_query_hash() {
        let route = match_route("/about", "/about?lang=en#team").unwrap();
        assert_eq!(route.query.get("lang").map(String::as_str), Some("en"));
        assert_eq!(route.hash, "team");
    }

    #[test]
    fn matches_parameter_route() {
        let route = match_route("/users/:id", "/users/Alice%20Smith").unwrap();
        assert_eq!(
            route.params.get("id").map(String::as_str),
            Some("Alice Smith")
        );
    }

    #[test]
    fn rejects_segment_count_mismatch() {
        assert!(match_route("/users/:id", "/users").is_none());
        assert!(match_route("/users/:id", "/users/1/posts").is_none());
    }

    #[test]
    fn matches_unknown_wildcard() {
        assert!(match_route("*", "/missing/page").is_some());
    }

    #[test]
    fn splits_and_decodes_query_values() {
        let (path, query, hash) = split_location("/search?q=hello+world&sort=new#top");
        assert_eq!(path, "/search");
        assert_eq!(query.get("q").map(String::as_str), Some("hello world"));
        assert_eq!(hash, "top");
    }
}

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PwaConfig {
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_short_name")]
    pub short_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_start_url")]
    pub start_url: String,
    #[serde(default = "default_scope")]
    pub scope: String,
    #[serde(default = "default_display")]
    pub display: String,
    #[serde(default = "default_theme_color")]
    pub theme_color: String,
    #[serde(default = "default_background_color")]
    pub background_color: String,
    #[serde(default = "default_offline_fallback")]
    pub offline_fallback: String,
    #[serde(default = "default_icons")]
    pub icons: Vec<PwaIcon>,
}

impl Default for PwaConfig {
    fn default() -> Self {
        Self {
            name: default_name(),
            short_name: default_short_name(),
            description: String::new(),
            start_url: default_start_url(),
            scope: default_scope(),
            display: default_display(),
            theme_color: default_theme_color(),
            background_color: default_background_color(),
            offline_fallback: default_offline_fallback(),
            icons: default_icons(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PwaIcon {
    pub src: String,
    pub sizes: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

fn default_name() -> String {
    "FastUI App".to_owned()
}
fn default_short_name() -> String {
    "FastUI".to_owned()
}
fn default_start_url() -> String {
    "./".to_owned()
}
fn default_scope() -> String {
    "./".to_owned()
}
fn default_display() -> String {
    "standalone".to_owned()
}
fn default_theme_color() -> String {
    "#ffffff".to_owned()
}
fn default_background_color() -> String {
    "#ffffff".to_owned()
}
fn default_offline_fallback() -> String {
    "/index.html".to_owned()
}
fn default_icons() -> Vec<PwaIcon> {
    Vec::new()
}

impl PwaConfig {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn manifest_json(&self) -> Result<String, serde_json::Error> {
        let mut manifest = BTreeMap::new();
        manifest.insert("name", serde_json::to_value(&self.name)?);
        manifest.insert("short_name", serde_json::to_value(&self.short_name)?);
        manifest.insert("description", serde_json::to_value(&self.description)?);
        manifest.insert("start_url", serde_json::to_value(&self.start_url)?);
        manifest.insert("scope", serde_json::to_value(&self.scope)?);
        manifest.insert("display", serde_json::to_value(&self.display)?);
        manifest.insert("theme_color", serde_json::to_value(&self.theme_color)?);
        manifest.insert(
            "background_color",
            serde_json::to_value(&self.background_color)?,
        );
        manifest.insert("icons", serde_json::to_value(&self.icons)?);
        serde_json::to_string_pretty(&manifest)
    }
}

pub fn asset_manifest_json(assets: &[String]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&assets)
}

pub fn service_worker_js(cache_name: &str, assets: &[String], offline_fallback: &str) -> String {
    let quoted_assets: Vec<String> = assets
        .iter()
        .map(|asset| serde_json::to_string(asset).unwrap_or_else(|_| "\"\"".to_owned()))
        .collect();
    format!(
        r#"const CACHE_NAME = "{cache_name}";
const APP_ASSETS = [{assets}];

self.addEventListener("install", event => {{
  event.waitUntil(
    caches.open(CACHE_NAME)
      .then(cache => cache.addAll(APP_ASSETS))
      .then(() => self.skipWaiting())
  );
}});

self.addEventListener("activate", event => {{
  event.waitUntil(
    caches.keys()
      .then(names => Promise.all(names.filter(name => name.startsWith("fastui-") && name !== CACHE_NAME).map(name => caches.delete(name))))
      .then(() => self.clients.claim())
  );
}});

self.addEventListener("fetch", event => {{
  if (event.request.method !== "GET") return;
  const url = new URL(event.request.url);
  if (url.origin !== self.location.origin) return;

  if (event.request.mode === "navigate") {{
    event.respondWith(
      fetch(event.request)
        .then(response => {{
          if (response.ok) {{
            const copy = response.clone();
            caches.open(CACHE_NAME).then(cache => cache.put(event.request, copy));
          }}
          return response;
        }})
        .catch(() =>
          caches.match(event.request).then(cached => cached || caches.match("{offline_fallback}"))
        )
    );
    return;
  }}

  event.respondWith(
    caches.match(event.request).then(cached => cached || fetch(event.request).then(response => {{
      if (response.ok) {{
        const copy = response.clone();
        caches.open(CACHE_NAME).then(cache => cache.put(event.request, copy));
      }}
      return response;
    }}))
  );
}});
"#,
        assets = quoted_assets.join(", "),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_manifest_fields() {
        let config = PwaConfig::default();
        let manifest = config.manifest_json().unwrap();
        assert!(manifest.contains("\"name\""));
        assert!(manifest.contains("\"display\""));
        assert!(manifest.contains("\"standalone\""));
    }

    #[test]
    fn parses_custom_pwa_config() {
        let config = PwaConfig::from_json(
            r#"{"name":"Demo","short_name":"Demo","start_url":"/","offline_fallback":"/offline.html"}"#,
        )
        .unwrap();
        assert_eq!(config.name, "Demo");
        assert_eq!(config.offline_fallback, "/offline.html");
    }

    #[test]
    fn service_worker_cleans_old_fastui_caches() {
        let worker = service_worker_js(
            "fastui-v1",
            &["/index.html".to_owned(), "/app.wasm".to_owned()],
            "/index.html",
        );
        assert!(worker.contains("fastui-v1"));
        assert!(worker.contains("name.startsWith(\"fastui-\")"));
        assert!(worker.contains("caches.delete(name)"));
    }

    #[test]
    fn service_worker_uses_network_first_navigation_with_offline_fallback() {
        let worker = service_worker_js(
            "fastui-v1",
            &["/".to_owned(), "/index.html".to_owned()],
            "/index.html",
        );
        let nav_index = worker.find("event.request.mode === \"navigate\"").unwrap();
        let nav_block = &worker[nav_index..];
        let fetch_pos = nav_block.find("fetch(event.request)").unwrap();
        let catch_pos = nav_block.find(".catch(").unwrap();
        assert!(fetch_pos < catch_pos);
        assert!(nav_block[catch_pos..].contains("caches.match(\"/index.html\")"));
    }

    #[test]
    fn asset_manifest_is_json_array() {
        let json = asset_manifest_json(&["/index.html".to_owned(), "/app.js".to_owned()]).unwrap();
        assert!(json.starts_with("["));
        assert!(json.contains("/app.js"));
    }
}

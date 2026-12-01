import * as app from "./pkg/fastui_wasm_runtime_app.js";

async function activate() {
  await app.default(new URL("./pkg/fastui_wasm_runtime_app_bg.wasm", import.meta.url));
  window.fastui = app; // expose generated wasm exports for tests
  document.body.dataset.activated = "true";
}

activate().catch((error) => {
  console.error("FastUI wasm-runtime app activation failed:", error);
  document.body.dataset.activationError = String(error && error.message ? error.message : error);
});

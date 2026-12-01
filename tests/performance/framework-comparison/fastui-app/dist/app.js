import * as app from "./pkg/fastui_perf_app.js";
await app.default(new URL("./pkg/fastui_perf_app_bg.wasm", import.meta.url));
window.__app = app;
window.__setCount = (n) => app.set_count(n);
window.__insertItem = (k, v) => app.keyed_insert(k, v);
window.__reverse = () => app.keyed_reorder_reverse();
window.__setLabel = (s) => app.set_label(s);
document.body.dataset.activated = "true";

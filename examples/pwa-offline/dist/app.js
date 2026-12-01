async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();
  document.querySelector("#pwa-status").textContent = "WASM activated (offline-ready when SW active).";
}

activate().catch(console.error);

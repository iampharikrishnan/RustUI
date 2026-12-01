async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const status = document.querySelector("#api-status");
  const output = document.querySelector("#api-output");
  let activeController = null;

  document.querySelector("#load-btn").addEventListener("click", async () => {
    if (activeController) activeController.abort();
    activeController = new AbortController();
    status.textContent = "Loading...";
    try {
      const res = await fetch("/app.js", { signal: activeController.signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const text = await res.text();
      output.textContent = text;
      status.textContent = `Loaded ${text.length} bytes`;
    } catch (error) {
      status.textContent = error.name === "AbortError" ? "Cancelled" : `Error: ${error.message}`;
    }
  });

  document.querySelector("#cancel-btn").addEventListener("click", () => {
    if (activeController) activeController.abort();
  });
}

activate().catch(console.error);

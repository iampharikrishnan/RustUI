async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const status = document.querySelector("#worker-status");
  document.querySelector("#run-worker").addEventListener("click", () => {
    if (typeof Worker === "undefined") {
      status.textContent = "Worker unavailable; fallback ran on main thread.";
      return;
    }
    const source = `
      self.onmessage = event => {
        let sum = 0;
        for (let i = 0; i < event.data.iterations; i += 1) sum += (i % 7);
        self.postMessage({ sum });
      };
    `;
    const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
    const worker = new Worker(url);
    worker.onmessage = (event) => {
      status.textContent = `Worker completed sum=${event.data.sum}`;
      worker.terminate();
      URL.revokeObjectURL(url);
    };
    worker.onerror = (event) => {
      status.textContent = `Worker error: ${event.message}`;
      worker.terminate();
      URL.revokeObjectURL(url);
    };
    worker.postMessage({ iterations: 1000000 });
  });
}

activate().catch(console.error);

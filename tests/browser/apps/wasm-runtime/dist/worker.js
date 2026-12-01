// Minimal classic Web Worker used to exercise the fastui-worker wasm wrapper.
self.onmessage = (event) => {
  const data = event.data;
  if (data && data.kind === "echo") {
    self.postMessage({ id: data.id, payload: String(data.payload).toUpperCase() });
    return;
  }
  if (data && data.kind === "fail") {
    throw new Error("worker-requested-failure");
  }
  self.postMessage(data);
};

async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  const status = document.querySelector("#status");
  const update = (value) => {
    status.textContent = `Count: ${value}`;
  };
  update(instance.exports.fastui_count());
  document.querySelector("#inc").addEventListener("click", () => {
    update(instance.exports.fastui_increment());
  });
  document.querySelector("#dec").addEventListener("click", () => {
    update(instance.exports.fastui_decrement());
  });
}

activate().catch((error) => {
  console.error("FastUI Counter activation failed:", error);
});

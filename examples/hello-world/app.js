const imports = {
  env: {
    fastui_mark_ready() {
      const status = document.querySelector("#status");
      status.textContent = "WASM activated.";
    },
  },
};

async function activate() {
  const response = await fetch("./app.wasm");
  if (!response.ok) {
    throw new Error(`WASM download failed: ${response.status}`);
  }

  const { instance } = await WebAssembly.instantiateStreaming(response, imports);
  instance.exports.fastui_start();
}

activate().catch((error) => {
  const status = document.querySelector("#status");
  status.textContent = `WASM activation failed: ${error.message}`;
  console.error(error);
});

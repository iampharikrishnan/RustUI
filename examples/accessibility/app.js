async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const form = document.querySelector("#a11y-form");
  const input = document.querySelector("#display-name");
  const status = document.querySelector("#a11y-status");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (!form.checkValidity()) {
      input.focus();
      form.reportValidity();
      return;
    }
    status.textContent = `Saved profile for ${input.value.trim()}`;
  });
}

activate().catch(console.error);

async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const form = document.querySelector("#signup-form");
  const status = document.querySelector("#form-status");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (!form.checkValidity()) {
      form.reportValidity();
      return;
    }
    const email = document.querySelector("#email").value;
    status.textContent = `Validated submission for ${email}`;
  });
}

activate().catch(console.error);

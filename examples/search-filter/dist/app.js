const items = ["Static HTML", "Signals", "Direct DOM", "Router", "Workers", "PWA"];

async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const input = document.querySelector("#query");
  const list = document.querySelector("#results");
  const render = (term) => {
    const q = term.trim().toLowerCase();
    list.textContent = "";
    for (const item of items) {
      if (!q || item.toLowerCase().includes(q)) {
        const li = document.createElement("li");
        li.textContent = item;
        list.appendChild(li);
      }
    }
  };
  render("");
  input.addEventListener("input", () => render(input.value));
}

activate().catch(console.error);

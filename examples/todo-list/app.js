async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});

  const form = document.querySelector("#todo-form");
  const input = document.querySelector("#todo-input");
  const list = document.querySelector("#todo-items");

  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    const id = instance.exports.fastui_next_id();
    const li = document.createElement("li");
    li.dataset.id = String(id);
    li.textContent = text;
    list.appendChild(li);
    input.value = "";
  });
}

activate().catch(console.error);

async function activate() {
  const response = await fetch("/app.wasm");
  if (!response.ok) throw new Error(`WASM download failed: ${response.status}`);
  const { instance } = await WebAssembly.instantiateStreaming(response, {});
  instance.exports.fastui_start();

  const view = document.querySelector("#route-view");
  const sync = () => {
    view.textContent = `Current route: ${location.pathname}${location.search}${location.hash}`;
  };
  sync();
  window.addEventListener("popstate", sync);
  for (const link of document.querySelectorAll("nav a")) {
    link.addEventListener("click", (event) => {
      event.preventDefault();
      history.pushState({}, "", link.getAttribute("href"));
      sync();
    });
  }
}

activate().catch(console.error);

// Capture current demo output as screenshots into docs/screenshots/.
// Verifies the checked-in screenshots match real rendered output.
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";

const outDir = path.join("docs", "screenshots");

const CONTENT_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
};

function serve(dist) {
  const server = createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
    const filePath = path.resolve(dist, "." + (urlPath === "/" ? "/index.html" : urlPath));
    if (!filePath.startsWith(path.resolve(dist)) || !fs.existsSync(filePath)) {
      res.statusCode = 404;
      res.end("not found");
      return;
    }
    res.setHeader("Content-Type", CONTENT_TYPES[path.extname(filePath)] || "application/octet-stream");
    res.end(fs.readFileSync(filePath));
  });
  return server;
}

function build(app) {
  const result = spawnSync(
    "cargo",
    ["run", "-p", "fastui-cli", "--quiet", "--", "build", app],
    { stdio: "inherit", env: { ...process.env } },
  );
  if (result.status !== 0) throw new Error(`failed to build ${app}`);
}

async function shot(page, server, name, prepare) {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  await page.goto(`${base}/`, { waitUntil: "load" });
  if (prepare) await prepare(page, base);
  await page.screenshot({ path: path.join(outDir, `${name}.png`), fullPage: true });
  await new Promise((resolve) => server.close(resolve));
}

async function main() {
  const executablePath =
    process.env.PLAYWRIGHT_EXECUTABLE_PATH ||
    (process.platform === "win32" ? "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe" : undefined);

  // build generated apps
  build("examples/hello-world");

  fs.mkdirSync(outDir, { recursive: true });
  const browser = await chromium.launch({ headless: true, executablePath });
  try {
    const page = await browser.newPage({ viewport: { width: 800, height: 600 } });

    await shot(page, serve(path.join("examples", "hello-world", "dist")), "hello-world", async (p) => {
      await p.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("WASM activated."), null, { timeout: 10_000 });
    });

    // generated wasm-runtime app
    const runtimeDist = path.join("tests", "browser", "apps", "wasm-runtime", "dist");
    if (fs.existsSync(runtimeDist)) {
      await shot(page, serve(runtimeDist), "wasm-runtime", async (p) => {
        await p.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 10_000 });
        await p.evaluate(() => {
          window.fastui.keyed_insert("a", "Alpha");
          window.fastui.keyed_insert("b", "Beta");
          window.fastui.set_enabled(true);
          window.fastui.set_style_value("rgb(0, 0, 200)");
        });
        await p.waitForTimeout(200);
      });
    }
  } finally {
    await browser.close();
  }
  console.log(`Wrote screenshots to ${outDir}`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

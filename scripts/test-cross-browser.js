// Cross-browser smoke validation across representative engines.
//
// Builds the generated wasm-runtime app, serves it, and runs core checks on
// every available representative browser. Safari itself is not available on
// Windows; Playwright WebKit is used as an engine proxy. Constrained hardware
// is not available in this environment.
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { chromium, firefox, webkit } from "playwright";

const appDir = path.join("tests", "browser", "apps", "wasm-runtime");
const dist = path.join(appDir, "dist");

const CONTENT_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
};

function build() {
  const result = spawnSync(process.execPath, ["scripts/build-wasm-app.js"], { stdio: "inherit" });
  if (result.status !== 0) throw new Error("failed to build generated wasm-runtime app");
}

function serve() {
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

async function runChecks(browserType, label, baseURL, executablePath) {
  const browser = await browserType.launch(executablePath ? { executablePath } : {});
  const failures = [];
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    await page.goto(`${baseURL}/`, { waitUntil: "load" });
    await page.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 20_000 });

    // reactive text + event
    await page.click("#inc");
    const count = await page.locator("#count-value").textContent();
    if (count !== "1") failures.push(`count=${count} expected 1`);

    // class update
    await page.click("#toggle");
    const cls = await page.locator("#class-target").getAttribute("class");
    if (!cls || !cls.split(/\s+/).includes("active")) failures.push(`class=${cls} missing active`);

    // style update
    await page.evaluate(() => window.fastui.set_style_value("rgb(255, 0, 0)"));
    await page.waitForFunction(
      () => getComputedStyle(document.querySelector("#style-target")).color === "rgb(255, 0, 0)",
      null,
      { timeout: 5_000 },
    ).catch(() => failures.push("style not applied"));

    // keyed list identity
    await page.evaluate(() => {
      window.fastui.keyed_insert("a", "A");
      window.fastui.keyed_insert("b", "B");
    });
    const keyed = await page.locator("#keyed-list li").count();
    if (keyed !== 2) failures.push(`keyed count=${keyed} expected 2`);

    // fetch through fastui-browser
    const ok = await page.evaluate(async (u) => {
      try { return (await window.fastui.fetch_ok(u)).length > 0; } catch { return false; }
    }, `${baseURL}/app.js`);
    if (!ok) failures.push("fetch_ok failed");

    // router wrapper
    const match = await page.evaluate(() => JSON.parse(window.fastui.router_match("/x/:id", "/x/1")));
    if (!match.matched) failures.push("router_match failed");

    // worker wrapper
    await page.evaluate(() => window.fastui.worker_roundtrip("hi"));
    await page.waitForFunction(() => document.querySelector("#worker-result")?.textContent === "HI", null, { timeout: 5_000 }).catch(() => failures.push("worker failed"));

    if (errors.length) failures.push(`page errors: ${errors.join("; ")}`);
  } finally {
    await browser.close();
  }
  return { label, ok: failures.length === 0, failures };
}

async function main() {
  build();
  const server = serve();
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const baseURL = `http://127.0.0.1:${server.address().port}`;

  const systemChrome = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe";
  const systemEdge = "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe";

  const targets = [
    { type: chromium, label: "Chromium (Playwright)", executablePath: undefined },
    { type: firefox, label: "Firefox (Playwright)", executablePath: undefined },
    { type: webkit, label: "WebKit (Playwright, Safari engine proxy)", executablePath: undefined },
  ];
  if (fs.existsSync(systemChrome)) targets.push({ type: chromium, label: "Google Chrome (system)", executablePath: systemChrome });
  if (fs.existsSync(systemEdge)) targets.push({ type: chromium, label: "Microsoft Edge (system)", executablePath: systemEdge });

  const results = [];
  for (const t of targets) {
    try {
      results.push(await runChecks(t.type, t.label, baseURL, t.executablePath));
    } catch (error) {
      results.push({ label: t.label, ok: false, failures: [String(error)] });
    }
  }
  await new Promise((resolve) => server.close(resolve));

  const report = { measuredAt: new Date().toISOString(), note: "local; Safari not available on Windows; no constrained hardware", results };
  const out = path.join("docs", "benchmarks", "cross-browser.json");
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, `${JSON.stringify(report, null, 2)}\n`);
  console.log(JSON.stringify(report, null, 2));

  if (results.some((r) => !r.ok)) process.exitCode = 1;
}

main().catch((error) => { console.error(error); process.exit(1); });

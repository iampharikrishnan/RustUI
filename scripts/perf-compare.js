// Framework comparison: an app made with FastUI (wasm) vs a normal web app with JS.
// Separate apps live in tests/performance/framework-comparison/{fastui-app,vanilla-js}.
// Measures payload, startup-to-interactive, update latency, and DOM mutation counts
// for EQUIVALENT workloads. Local single-machine; no claim of superiority.
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { chromium } from "playwright";

const base = path.join("tests", "performance", "framework-comparison");
const fastuiApp = path.join(base, "fastui-app");
const vanillaApp = path.join(base, "vanilla-js");

const CONTENT_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
};

function run(cmd, args) {
  const r = spawnSync(cmd, args, { stdio: "inherit" });
  if (r.error) throw r.error;
  if (r.status !== 0) throw new Error(`${cmd} ${args.join(" ")} -> ${r.status}`);
}

function buildFastui() {
  run("cargo", ["build", "--manifest-path", path.join(fastuiApp, "Cargo.toml"), "--target", "wasm32-unknown-unknown", "--release"]);
  const wasmName = "fastui_perf_app";
  const targetRoot = path.join(fastuiApp, "target", "wasm32-unknown-unknown", "release");
  const wasm = [path.join(targetRoot, `${wasmName}.wasm`), path.join(targetRoot, `${wasmName}_bg.wasm`)].find((p) => fs.existsSync(p));
  if (!wasm) throw new Error("fastui perf app wasm not found");
  const dist = path.join(fastuiApp, "dist");
  const pkg = path.join(dist, "pkg");
  fs.rmSync(dist, { recursive: true, force: true });
  fs.mkdirSync(pkg, { recursive: true });
  run("wasm-bindgen", ["--target", "web", "--out-dir", pkg, "--out-name", wasmName, wasm]);
  fs.copyFileSync(path.join(fastuiApp, "index.html"), path.join(dist, "index.html"));
  fs.copyFileSync(path.join(fastuiApp, "app.js"), path.join(dist, "app.js"));
  return dist;
}

function buildVanilla() {
  const dist = path.join(vanillaApp, "dist");
  fs.rmSync(dist, { recursive: true, force: true });
  fs.mkdirSync(dist, { recursive: true });
  fs.copyFileSync(path.join(vanillaApp, "index.html"), path.join(dist, "index.html"));
  fs.copyFileSync(path.join(vanillaApp, "app.js"), path.join(dist, "app.js"));
  return dist;
}

function serve(dist) {
  const server = createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
    const filePath = path.resolve(dist, "." + (urlPath === "/" ? "/index.html" : urlPath));
    if (!filePath.startsWith(path.resolve(dist)) || !fs.existsSync(filePath)) { res.statusCode = 404; res.end("nf"); return; }
    res.setHeader("Content-Type", CONTENT_TYPES[path.extname(filePath)] || "application/octet-stream");
    res.end(fs.readFileSync(filePath));
  });
  return server;
}

function payload(dist) {
  let total = 0;
  const files = {};
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) walk(p);
      else { const sz = fs.statSync(p).size; total += sz; files[path.relative(dist, p).replace(/\\/g, "/")] = sz; }
    }
  };
  walk(dist);
  return { total, files };
}

function summarize(values) {
  const s = [...values].sort((a, b) => a - b);
  const pick = (p) => (s.length ? Number(s[Math.round((s.length - 1) * p)].toFixed(4)) : 0);
  return { samples: s.length, min: pick(0), p50: pick(0.5), p95: pick(0.95), max: pick(1) };
}

async function measureApp(page, baseURL, samples) {
  // startup-to-interactive
  const startupSamples = [];
  for (let i = 0; i < samples; i += 1) {
    const t0 = Date.now();
    await page.goto(`${baseURL}/`, { waitUntil: "load" });
    await page.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 15_000 });
    startupSamples.push(Date.now() - t0);
  }

  await page.goto(`${baseURL}/`, { waitUntil: "load" });
  await page.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 15_000 });

  // seed list of 100 keyed items
  await page.evaluate(() => { for (let i = 0; i < 100; i += 1) window.__insertItem(`k${i}`, `Item ${i}`); });
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));

  // workloads via DOM-visible functions
  const workloads = {};
  workloads.counterSet = await measureSimple(page, samples, (i) => `window.__setCount(${i})`);
  workloads.labelUpdate = await measureSimple(page, samples, (i) => `window.__setLabel("value-${i}")`);
  workloads.listReverse = await measureSimple(page, samples, () => `window.__reverse()`);
  workloads.listInsert = await measureSimple(page, samples, (i) => `window.__insertItem("extra${i}", "X ${i}")`);
  return { startupMs: summarize(startupSamples), workloads };
}

async function measureSimple(page, samples, opFor) {
  const ms = []; const muts = [];
  for (let i = 0; i < samples; i += 1) {
    const measured = await page.evaluate(async (opSrc) => {
      const op = () => { /* eslint-disable-next-line no-eval */ eval(opSrc); };
      const app = document.getElementById("app");
      let mutationCount = 0;
      const obs = new MutationObserver((rs) => { mutationCount += rs.length; });
      obs.observe(app, { childList: true, subtree: true, attributes: true, characterData: true });
      const t0 = performance.now();
      op(); // synchronous work
      const t1 = performance.now(); // measure sync work, no rAF floor
      await new Promise((r) => setTimeout(r, 0)); // flush mutation records
      obs.disconnect();
      return { ms: t1 - t0, mutationCount };
    }, opFor(i));
    ms.push(measured.ms); muts.push(measured.mutationCount);
  }
  return { ms: summarize(ms), mutationCount: summarize(muts) };
}

async function main() {
  const samples = 15;
  const executablePath = process.env.PLAYWRIGHT_EXECUTABLE_PATH ||
    (process.platform === "win32" ? "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe" : undefined);

  const fastuiDist = buildFastui();
  const vanillaDist = buildVanilla();

  const browser = await chromium.launch({ headless: true, executablePath });
  const results = {};
  try {
    for (const [name, dist] of [["fastui", fastuiDist], ["vanilla-js", vanillaDist]]) {
      const server = serve(dist);
      await new Promise((r) => server.listen(0, "127.0.0.1", r));
      const baseURL = `http://127.0.0.1:${server.address().port}`;
      const page = await browser.newPage();
      const measured = await measureApp(page, baseURL, samples);
      results[name] = { payload: payload(dist), ...measured };
      await page.close();
      await new Promise((r) => server.close(r));
    }
  } finally {
    await browser.close();
  }

  const report = {
    status: "measured-local-chromium-fastui-vs-vanilla-js",
    measuredAt: new Date().toISOString(),
    platform: { os: `${process.platform} ${os.release()}`, node: process.version, cpuModel: os.cpus()[0]?.model ?? "unknown", samples },
    note: "Equivalent workloads; NOT a claim of superiority. FastUI pays one-time WASM download+init. Local single run.",
    apps: { fastui: fastuiDist, "vanilla-js": vanillaDist },
    results,
  };
  const out = path.join(base, "perf-report.json");
  fs.writeFileSync(out, `${JSON.stringify(report, null, 2)}\n`);
  console.log(`Wrote ${out}`);
  console.log(JSON.stringify(results, null, 2));
}

main().catch((e) => { console.error(e); process.exit(1); });


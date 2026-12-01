// Phase 6: browser-side batching vs direct FastUI runtime updates.
//
// Measures the generated wasm-runtime app in headless Chromium: number of
// effect re-runs (DOM updates) and elapsed wall time for N signal writes,
// comparing `Signal::set` in a loop (direct) vs inside `fastui_runtime::batch`.
import { spawnSync } from "node:child_process";
import { createServer } from "node:http";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { chromium } from "playwright";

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

function summarize(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const pick = (p) => (sorted.length ? Number(sorted[Math.round((sorted.length - 1) * p)].toFixed(4)) : 0);
  return { samples: sorted.length, minMs: pick(0), p50Ms: pick(0.5), p95Ms: pick(0.95), maxMs: pick(1) };
}

async function main() {
  build();
  const server = serve();
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const baseURL = `http://127.0.0.1:${server.address().port}`;

  const executablePath =
    process.env.PLAYWRIGHT_EXECUTABLE_PATH ||
    (process.platform === "win32" ? "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe" : undefined);

  const browser = await chromium.launch({ headless: true, executablePath });
  try {
    const page = await browser.newPage();
    await page.goto(`${baseURL}/`, { waitUntil: "load" });
    await page.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 15_000 });

    const sizes = [10, 100, 1000];
    const samples = 15;
    const results = {};

    for (const n of sizes) {
      const directTimes = [];
      const batchTimes = [];
      let directRuns = 0;
      let batchRuns = 0;
      for (let r = 0; r < samples; r += 1) {
        const direct = await page.evaluate((nn) => JSON.parse(window.fastui.bench_direct(nn)), n);
        const batched = await page.evaluate((nn) => JSON.parse(window.fastui.bench_batch(nn)), n);
        directTimes.push(direct.elapsedMs);
        batchTimes.push(batched.elapsedMs);
        directRuns = direct.effectRuns;
        batchRuns = batched.effectRuns;
      }
      results[`n=${n}`] = {
        direct: { ...summarize(directTimes), effectRunsPerUpdateCycle: directRuns },
        batch: { ...summarize(batchTimes), effectRunsPerUpdateCycle: batchRuns },
      };
    }

    const report = {
      status: "measured-local-chromium-fastui-runtime",
      measuredAt: new Date().toISOString(),
      platform: {
        os: `${process.platform} ${os.release()}`,
        node: process.version,
        browser: `Chromium ${browser.version()}`,
      },
      app: "generated wasm-runtime app (fastui-runtime signals + bound DOM text)",
      method:
        "For N signal writes, count effect re-runs (DOM text updates) and wall time. direct = Signal::set in a loop; batch = same loop inside fastui_runtime::batch. 15 samples per workload.",
      workloads: results,
      limitations: [
        "Local headless Chromium on one machine; not a stable CI runner.",
        "Measures effect re-run count + wall time, not full paint/layout.",
      ],
    };

    const output = path.join("docs", "benchmarks", "runtime-batching.json");
    fs.mkdirSync(path.dirname(output), { recursive: true });
    fs.writeFileSync(output, `${JSON.stringify(report, null, 2)}\n`);
    console.log(`Wrote ${output}`);
    console.log(JSON.stringify(results, null, 2));
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

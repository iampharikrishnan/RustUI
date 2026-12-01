import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { chromium } from "playwright";

const dist = "examples/hello-world/dist";
const files = ["index.html", "app.js", "app.wasm"];

const workloads = [
  "minimal-hello-world",
  "static-large-page",
  "counter",
  "form-multiple-bindings",
  "conditional-region",
  "large-list-initial-render",
  "list-insert-remove-reorder",
  "many-independent-signals",
  "frequent-update",
  "navigation",
  "api-data-update",
  "pwa-first-repeat-load",
  "worker-without-offloading",
];

function summarize(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const pick = (p) => {
    if (sorted.length === 0) return 0;
    const idx = Math.round((sorted.length - 1) * p);
    return Number(sorted[idx].toFixed(3));
  };
  return {
    samples: sorted.length,
    minMs: pick(0),
    p50Ms: pick(0.5),
    p95Ms: pick(0.95),
    p99Ms: pick(0.99),
    maxMs: pick(1),
  };
}

function measureArtifacts(dir, names) {
  const out = {};
  for (const name of names) {
    const file = path.join(dir, name);
    if (!fs.existsSync(file)) continue;
    const bytes = fs.readFileSync(file);
    out[name] = {
      raw: bytes.length,
      gzip: zlib.gzipSync(bytes, { level: 9 }).length,
      brotli: zlib.brotliCompressSync(bytes, {
        params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
      }).length,
    };
  }
  return out;
}

function runCargo(args) {
  const result = spawnSync("cargo", args, { stdio: "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`cargo ${args.join(" ")} exited with status ${result.status}`);
  }
}

async function waitForServer(url, proc, getSpawnError, timeoutMs = 60_000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const spawnError = getSpawnError();
    if (spawnError) throw spawnError;
    if (proc.exitCode !== null || proc.signalCode !== null) {
      throw new Error(`Dev server exited before becoming ready (${proc.exitCode ?? proc.signalCode})`);
    }
    try {
      const res = await fetch(url);
      if (res.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`Timed out waiting for dev server at ${url}`);
}

async function withDevServer(fn) {
  const executable = path.resolve(
    "target",
    "debug",
    process.platform === "win32" ? "fastui.exe" : "fastui",
  );
  if (!fs.existsSync(executable)) {
    throw new Error(`Missing dev server executable: ${executable}`);
  }
  const proc = spawn(executable, ["dev", "examples/hello-world"], {
    stdio: "ignore",
  });
  let spawnError;
  proc.once("error", (error) => {
    spawnError = error;
  });
  try {
    await waitForServer("http://127.0.0.1:4173/", proc, () => spawnError);
    return await fn();
  } finally {
    if (proc.exitCode === null && proc.signalCode === null) {
      const closed = new Promise((resolve) => proc.once("close", resolve));
      proc.kill();
      await closed;
    }
  }
}

async function runBrowserBenchmarks(executablePath) {
  const browser = await chromium.launch({
    headless: true,
    executablePath,
    args: ["--enable-precise-memory-info"],
  });
  const browserVersion = browser.version();

  try {
    // 1. Cold & warm startup on hello-world
    const coldTimes = [];
    const warmTimes = [];
    for (let i = 0; i < 10; i += 1) {
      const ctx = await browser.newContext();
      const page = await ctx.newPage();
      const t0 = performance.now();
      await page.goto("http://127.0.0.1:4173/", { waitUntil: "load" });
      await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("WASM activated."));
      coldTimes.push(performance.now() - t0);

      const t1 = performance.now();
      await page.reload({ waitUntil: "load" });
      await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("WASM activated."));
      warmTimes.push(performance.now() - t1);
      await ctx.close();
    }

    const ctx = await browser.newContext();
    const page = await ctx.newPage();
    await page.goto("http://127.0.0.1:4173/", { waitUntil: "load" });

    // 2. DOM text updates, append/remove, conditional toggle, keyed vs unkeyed list reorder, navigation, memory
    const domBench = await page.evaluate(async () => {
      const textSamples = [];
      const mutateSamples = [];
      const conditionalSamples = [];
      const fullReplaceListSamples = [];
      const keyedReorderSamples = [];
      const navSamples = [];

      const host = document.createElement("div");
      document.body.appendChild(host);

      // Text node direct updates (1000 updates x 15 runs)
      const textNode = document.createTextNode("0");
      host.appendChild(textNode);
      for (let r = 0; r < 15; r += 1) {
        const t0 = performance.now();
        for (let i = 0; i < 1000; i += 1) {
          textNode.data = String(i);
        }
        textSamples.push(performance.now() - t0);
      }

      // Append + remove 1000 nodes x 15 runs
      for (let r = 0; r < 15; r += 1) {
        const t0 = performance.now();
        for (let i = 0; i < 1000; i += 1) {
          const n = document.createTextNode(String(i));
          host.appendChild(n);
          host.removeChild(n);
        }
        mutateSamples.push(performance.now() - t0);
      }

      // Conditional toggle 1000 times x 15 runs
      const anchor = document.createComment("if");
      const branch = document.createElement("span");
      branch.textContent = "visible";
      host.appendChild(anchor);
      for (let r = 0; r < 15; r += 1) {
        const t0 = performance.now();
        for (let i = 0; i < 1000; i += 1) {
          if (i % 2 === 0) host.insertBefore(branch, anchor);
          else if (branch.parentNode) host.removeChild(branch);
        }
        conditionalSamples.push(performance.now() - t0);
      }
      if (branch.parentNode) host.removeChild(branch);

      // 500-item list reverse: full replacement vs keyed node reuse (15 runs)
      const ulFull = document.createElement("ul");
      const ulKeyed = document.createElement("ul");
      host.appendChild(ulFull);
      host.appendChild(ulKeyed);
      const keyedMap = new Map();
      for (let i = 0; i < 500; i += 1) {
        const li = document.createElement("li");
        li.textContent = `Item ${i}`;
        keyedMap.set(i, li);
        ulKeyed.appendChild(li);
      }
      let keys = Array.from({ length: 500 }, (_, i) => i);
      for (let r = 0; r < 15; r += 1) {
        keys = [...keys].reverse();
        const t0 = performance.now();
        while (ulFull.firstChild) ulFull.removeChild(ulFull.firstChild);
        for (const k of keys) {
          const li = document.createElement("li");
          li.textContent = `Item ${k}`;
          ulFull.appendChild(li);
        }
        fullReplaceListSamples.push(performance.now() - t0);

        const t1 = performance.now();
        let cursor = ulKeyed.firstChild;
        for (const k of keys) {
          const node = keyedMap.get(k);
          if (cursor !== node) ulKeyed.insertBefore(node, cursor);
          cursor = node.nextSibling;
        }
        keyedReorderSamples.push(performance.now() - t1);
      }

      // Navigation 1000 pushState calls x 10 runs
      for (let r = 0; r < 10; r += 1) {
        const t0 = performance.now();
        for (let i = 0; i < 1000; i += 1) {
          history.pushState({}, "", `/item/${i}`);
        }
        navSamples.push(performance.now() - t0);
      }
      history.replaceState({}, "", "/");

      const memoryBytes = performance.memory ? performance.memory.usedJSHeapSize : null;
      host.remove();
      return {
        textSamples,
        mutateSamples,
        conditionalSamples,
        fullReplaceListSamples,
        keyedReorderSamples,
        navSamples,
        memoryBytes,
      };
    });

    // 3. Worker startup and payload/compute break-even benchmark
    const workerBench = await page.evaluate(async () => {
      const workerCode = `
        self.onmessage = event => {
          const { buf, workIters } = event.data;
          const view = new Uint8Array(buf);
          let acc = view.length > 0 ? view[0] : 0;
          for (let i = 0; i < workIters; i += 1) acc = (acc + (i & 7)) | 0;
          self.postMessage({ acc, len: view.length });
        };
      `;
      const url = URL.createObjectURL(new Blob([workerCode], { type: "text/javascript" }));

      // Startup latency (10 samples)
      const startupSamples = [];
      for (let i = 0; i < 10; i += 1) {
        const t0 = performance.now();
        await new Promise((resolve) => {
          const w = new Worker(url);
          w.onmessage = () => {
            w.terminate();
            resolve();
          };
          w.postMessage({ buf: new ArrayBuffer(8), workIters: 0 });
        });
        startupSamples.push(performance.now() - t0);
      }

      const w = new Worker(url);
      const scenarios = [
        { label: "1KB_0iters", bytes: 1024, workIters: 0 },
        { label: "64KB_100kIters", bytes: 65536, workIters: 100_000 },
        { label: "512KB_2mIters", bytes: 524288, workIters: 2_000_000 },
        { label: "64KB_20mIters", bytes: 65536, workIters: 20_000_000 },
      ];
      const results = {};
      for (const s of scenarios) {
        const mainTimes = [];
        const cloneTimes = [];
        const transferTimes = [];
        for (let r = 0; r < 7; r += 1) {
          const srcBuf = new ArrayBuffer(s.bytes);
          new Uint8Array(srcBuf)[0] = 3;

          const tMain = performance.now();
          const view = new Uint8Array(srcBuf);
          let acc = view.length > 0 ? view[0] : 0;
          for (let i = 0; i < s.workIters; i += 1) acc = (acc + (i & 7)) | 0;
          mainTimes.push(performance.now() - tMain + (acc < 0 ? 0.0001 : 0));

          const cloneBuf = srcBuf.slice(0);
          const tClone = performance.now();
          await new Promise((resolve) => {
            w.onmessage = () => resolve();
            w.postMessage({ buf: cloneBuf, workIters: s.workIters });
          });
          cloneTimes.push(performance.now() - tClone);

          const xferBuf = srcBuf.slice(0);
          const tXfer = performance.now();
          await new Promise((resolve) => {
            w.onmessage = () => resolve();
            w.postMessage({ buf: xferBuf, workIters: s.workIters }, [xferBuf]);
          });
          transferTimes.push(performance.now() - tXfer);
        }
        results[s.label] = {
          mainTimes,
          cloneTimes,
          transferTimes,
        };
      }
      w.terminate();
      URL.revokeObjectURL(url);
      return { startupSamples, results };
    });

    await ctx.close();
    return {
      browserVersion,
      coldTimes,
      warmTimes,
      domBench,
      workerBench,
    };
  } finally {
    await browser.close();
  }
}

async function runPwaStartupComparison(executablePath) {
  const pwaConfigPath = "examples/hello-world/fastui-pwa.json";
  const previousConfig = fs.existsSync(pwaConfigPath)
    ? fs.readFileSync(pwaConfigPath, "utf8")
    : null;
  fs.writeFileSync(
    pwaConfigPath,
    JSON.stringify(
      {
        name: "FastUI App",
        short_name: "FastUI",
        start_url: "./",
        scope: "./",
        display: "standalone",
        offline_fallback: "/index.html",
      },
      null,
      2,
    ),
  );
  try {
    runCargo(["run", "-p", "fastui-cli", "--", "build", "examples/hello-world"]);
    const pwaArtifacts = measureArtifacts(dist, [
      "index.html",
      "app.js",
      "app.wasm",
      "manifest.webmanifest",
      "asset-manifest.json",
      "sw.js",
      "pwa.js",
    ]);

    const browser = await chromium.launch({ headless: true, executablePath });
    try {
      return await withDevServer(async () => {
        const uncontrolledSamples = [];
        const controlledSamples = [];
        for (let i = 0; i < 5; i += 1) {
          const ctx = await browser.newContext();
          const page = await ctx.newPage();
          const t0 = performance.now();
          await page.goto("http://127.0.0.1:4173/", { waitUntil: "load" });
          await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("WASM activated."));
          uncontrolledSamples.push(performance.now() - t0);

          await page.evaluate(async () => {
            await navigator.serviceWorker.ready;
          });
          const t1 = performance.now();
          await page.reload({ waitUntil: "load" });
          await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("WASM activated."));
          controlledSamples.push(performance.now() - t1);
          await ctx.close();
        }
        return { pwaArtifacts, uncontrolledSamples, controlledSamples };
      });
    } finally {
      await browser.close();
    }
  } finally {
    if (previousConfig === null) fs.rmSync(pwaConfigPath, { force: true });
    else fs.writeFileSync(pwaConfigPath, previousConfig);
    runCargo(["run", "-p", "fastui-cli", "--", "build", "examples/hello-world"]);
  }
}

async function main() {
  const executablePath =
    process.env.PLAYWRIGHT_EXECUTABLE_PATH ||
    (process.platform === "win32"
      ? "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"
      : undefined);

  // Build hello-world release and run Rust scheduler benchmark
  runCargo(["run", "-p", "fastui-cli", "--", "build", "examples/hello-world"]);
  const rustSchedulerRaw = execFileSync(
    "cargo",
    ["run", "-p", "fastui-runtime", "--example", "bench_scheduler", "--release", "--quiet"],
    { encoding: "utf8" },
  );
  const schedulerBench = JSON.parse(rustSchedulerRaw);
  const rustVersion = execFileSync("rustc", ["--version"], { encoding: "utf8" }).trim();
  const cargoVersion = execFileSync("cargo", ["--version"], { encoding: "utf8" }).trim();

  const artifacts = measureArtifacts(dist, files);
  const browserMetrics = await withDevServer(() => runBrowserBenchmarks(executablePath));
  const pwaMetrics = await runPwaStartupComparison(executablePath);

  const workerSummary = {};
  for (const [label, data] of Object.entries(browserMetrics.workerBench.results)) {
    workerSummary[label] = {
      mainThread: summarize(data.mainTimes),
      workerStructuredClone: summarize(data.cloneTimes),
      workerTransferable: summarize(data.transferTimes),
    };
  }

  const cpus = os.cpus();
  const report = {
    status: "measured-local-chromium-and-rust",
    measuredAt: new Date().toISOString(),
    platform: {
      os: `${process.platform} ${os.release()}`,
      cpuModel: cpus[0]?.model ?? "unknown",
      cpuLogicalCores: cpus.length,
      memoryBytes: os.totalmem(),
      node: process.version,
      rustc: rustVersion,
      cargo: cargoVersion,
      browser: `Chromium ${browserMetrics.browserVersion}`,
    },
    profile: {
      cargo: "release",
      target: "wasm32-unknown-unknown",
      optLevel: "z",
      lto: true,
      codegenUnits: 1,
      panic: "abort",
    },
    workloads,
    artifacts,
    pwaArtifacts: pwaMetrics.pwaArtifacts,
    measurements: {
      rustSchedulerOverhead: schedulerBench,
      browserStartup: {
        coldLoad: summarize(browserMetrics.coldTimes),
        warmReload: summarize(browserMetrics.warmTimes),
      },
      domOperations: {
        textUpdates1000: summarize(browserMetrics.domBench.textSamples),
        appendRemove1000: summarize(browserMetrics.domBench.mutateSamples),
        conditionalToggle1000: summarize(browserMetrics.domBench.conditionalSamples),
        list500FullReplaceReorder: summarize(browserMetrics.domBench.fullReplaceListSamples),
        list500KeyedReuseReorder: summarize(browserMetrics.domBench.keyedReorderSamples),
      },
      navigation1000PushState: summarize(browserMetrics.domBench.navSamples),
      usedJsHeapBytes: browserMetrics.domBench.memoryBytes,
      workerStartup: summarize(browserMetrics.workerBench.startupSamples),
      workerBreakEven: workerSummary,
      pwaLoadComparison: {
        uncontrolledFirstLoad: summarize(pwaMetrics.uncontrolledSamples),
        swControlledRepeatLoad: summarize(pwaMetrics.controlledSamples),
      },
    },
    limitations: [
      "Browser timing was measured locally on one Windows x64 developer machine in headless Chrome, not on constrained mobile hardware or a dedicated CI runner.",
      "Firefox and Safari were not installed/probed in this environment.",
      "External comparison frameworks (Solid, Svelte, Leptos) were not installed locally; only Vanilla DOM baselines (full-replace list vs keyed reuse, main thread vs Worker) were measured directly.",
      "DOM mutation benchmarks execute native browser DOM operations matching FastUI's direct-DOM model rather than a full end-to-end compiled multi-view app.",
    ],
  };

  const output = path.join("docs", "benchmarks", "phase15-report.json");
  fs.mkdirSync(path.dirname(output), { recursive: true });
  fs.writeFileSync(output, `${JSON.stringify(report, null, 2)}\n`);
  console.log(`Wrote ${output}`);
  console.log(JSON.stringify(report.measurements, null, 2));
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

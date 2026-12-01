import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";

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

const fixedDomWorkload = {
  name: "counter",
  initialValue: 0,
  updates: 1000,
  changedBindingsPerUpdate: 1,
  duplicatedWritesPerUpdate: 0,
};

const workloadFixtures = {
  counter: { operations: 1000, stateWrites: 1000, bindings: 1 },
  conditionalRegion: { operations: 1000, transitions: 1000, nodes: 2 },
  largeListInitialRender: { operations: 1, rows: 10000 },
  listInsertRemoveReorder: { operations: 300, insertions: 100, removals: 100, reorders: 100 },
  manyIndependentSignals: { operations: 10000, signals: 1000 },
  frequentUpdates: { operations: 10000, writesPerOperation: 1 },
  navigation: { operations: 1000, pushStateCalls: 1000 },
  workerWithAndWithoutOffloading: { operations: 100, payloadBytes: 65536 },
  pwaFirstAndRepeatLoad: { operations: 2, warm: false, repeatWarm: true },
};

const report = {
  status: "fixture-complete-payload-measured",
  measuredAt: new Date().toISOString(),
  platform: {
    os: `${process.platform} ${os.release()}`,
    node: process.version,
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
  fixture: fixedDomWorkload,
  workloadFixtures,
  artifacts: {},
  measurements: {
    browserTiming: "not-measured",
    startupTiming: "not-measured",
    updateTiming: "not-measured",
    memory: "not-measured",
    domMutationCount: "fixture-defined:1000-appends-and-removes",
  },
  limitations: [
    "No browser automation or Playwright harness is installed.",
    "No browser, device, CPU, cold/warm, or timing baseline was measured.",
    "No comparison framework baseline was measured.",
  ],
};

for (const name of files) {
  const file = path.join(dist, name);
  if (!fs.existsSync(file)) continue;
  const bytes = fs.readFileSync(file);
  report.artifacts[name] = {
    raw: bytes.length,
    gzip: zlib.gzipSync(bytes, { level: 9 }).length,
    brotli: zlib.brotliCompressSync(bytes, {
      params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
    }).length,
  };
}

const output = path.join("docs", "benchmarks", "phase15-report.json");
fs.mkdirSync(path.dirname(output), { recursive: true });
fs.writeFileSync(output, `${JSON.stringify(report, null, 2)}\n`);
console.log(`Wrote ${output}`);
console.log(JSON.stringify(report.artifacts, null, 2));

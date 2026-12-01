// Build the generated wasm-runtime test application into a served `dist/`.
//
// Pipeline: cargo build (wasm32-unknown-unknown, release) -> wasm-bindgen (web target)
// -> copy app shell (index.html, app.js, worker.js) + generated glue.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const appDir = path.join("tests", "browser", "apps", "wasm-runtime");
const appName = "fastui_wasm_runtime_app";
const dist = path.join(appDir, "dist");

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} exited with status ${result.status}`);
  }
}

function findWasm() {
  const targetRoot = path.join(appDir, "target", "wasm32-unknown-unknown", "release");
  const candidates = [
    path.join(targetRoot, `${appName}.wasm`),
    path.join(targetRoot, `${appName}_bg.wasm`),
  ];
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) return candidate;
  }
  throw new Error(`could not find built wasm artifact; searched ${candidates.join(", ")}`);
}

function main() {
  run("cargo", [
    "build",
    "--manifest-path",
    path.join(appDir, "Cargo.toml"),
    "--target",
    "wasm32-unknown-unknown",
    "--release",
  ]);

  const source = findWasm();
  const pkg = path.join(dist, "pkg");
  fs.rmSync(dist, { recursive: true, force: true });
  fs.mkdirSync(pkg, { recursive: true });

  run("wasm-bindgen", ["--target", "web", "--out-dir", pkg, "--out-name", appName, source]);

  fs.copyFileSync(path.join(appDir, "index.html"), path.join(dist, "index.html"));
  fs.copyFileSync(path.join(appDir, "app.js"), path.join(dist, "app.js"));
  fs.copyFileSync(path.join(appDir, "worker.js"), path.join(dist, "worker.js"));

  console.log(`Built generated wasm-runtime app at ${dist}`);
}

main();

import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";

const examplesDir = "examples";
const examples = fs
  .readdirSync(examplesDir, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name)
  .sort();

for (const name of examples) {
  const dir = path.join(examplesDir, name);
  const markup = path.join(dir, "app.fastui");
  if (fs.existsSync(markup)) {
    const parse = spawnSync("cargo", ["run", "-p", "fastui-cli", "--quiet", "--", "parse", markup], {
      stdio: "inherit",
    });
    if (parse.status !== 0) process.exit(parse.status ?? 1);
  }
  const build = spawnSync("cargo", ["run", "-p", "fastui-cli", "--quiet", "--", "build", dir], {
    stdio: "inherit",
  });
  if (build.status !== 0) process.exit(build.status ?? 1);
  if (!fs.existsSync(path.join(dir, "dist", "app.wasm"))) {
    console.error(`Missing dist/app.wasm for ${dir}`);
    process.exit(1);
  }
}

console.log(`Validated and built ${examples.length} FastUI examples.`);

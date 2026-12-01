import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";

const config = "examples/hello-world/fastui-pwa.json";
const previousConfig = fs.existsSync(config) ? fs.readFileSync(config, "utf8") : null;

fs.writeFileSync(
  config,
  JSON.stringify(
    {
      name: "FastUI App",
      short_name: "FastUI",
      description: "FastUI hello-world PWA",
      start_url: "./",
      scope: "./",
      display: "standalone",
      theme_color: "#ffffff",
      background_color: "#ffffff",
      offline_fallback: "/index.html",
    },
    null,
    2,
  ),
);

try {
  const test = spawnSync(
    process.execPath,
    [path.resolve("node_modules/@playwright/test/cli.js"), "test", "tests/browser/pwa.spec.js"],
    { stdio: "inherit" },
  );
  if (test.error) throw test.error;
  if (test.status !== 0) process.exitCode = test.status ?? 1;
} finally {
  if (previousConfig === null) fs.rmSync(config, { force: true });
  else fs.writeFileSync(config, previousConfig);
  const rebuild = spawnSync(
    "cargo",
    ["run", "-p", "fastui-cli", "--", "build", "examples/hello-world"],
    { stdio: "inherit" },
  );
  if (rebuild.error) throw rebuild.error;
  if (!process.exitCode && rebuild.status !== 0) {
    process.exitCode = rebuild.status ?? 1;
  }
}

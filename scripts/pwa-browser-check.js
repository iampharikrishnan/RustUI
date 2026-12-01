import fs from "node:fs";
import { spawnSync } from "node:child_process";

const config = "examples/hello-world/fastui-pwa.json";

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
    "npx",
    ["playwright", "test", "tests/browser/pwa.spec.js"],
    { stdio: "inherit", shell: true },
  );
  if (test.status !== 0) process.exitCode = test.status ?? 1;
} finally {
  fs.rmSync(config, { force: true });
  const rebuild = spawnSync(
    "cargo",
    ["run", "-p", "fastui-cli", "--", "build", "examples/hello-world"],
    { stdio: "inherit", shell: true },
  );
  if (!process.exitCode && rebuild.status !== 0) {
    process.exitCode = rebuild.status ?? 1;
  }
}

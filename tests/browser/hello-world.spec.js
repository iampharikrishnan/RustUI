import { test, expect } from "@playwright/test";
import fs from "node:fs";
import path from "node:path";

test("static HTML is visible before WASM activation", async ({ page }) => {
  await page.route("**/app.wasm", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 150));
    await route.continue();
  });
  await page.goto("/");
  const heading = page.getByRole("heading", { name: "Hello, FastUI" });
  await expect(heading).toBeVisible();
  await expect(page.locator("#status")).toHaveText("Rendered by static HTML.");
  const originalHeading = await heading.elementHandle();

  await expect(page.locator("#status")).toHaveText("WASM activated.");
  expect(
    await page.evaluate(
      (element) => element === document.querySelector("h1"),
      originalHeading,
    ),
  ).toBe(true);
});

test("WASM failure leaves static content visible", async ({ page }) => {
  await page.route("**/app.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
  await expect(page.locator("#status")).toContainText(
    "WASM activation failed:",
  );
});

test("PWA artifacts are absent by default", () => {
  const dist = path.join("examples", "hello-world", "dist");
  for (const name of [
    "manifest.webmanifest",
    "asset-manifest.json",
    "sw.js",
    "pwa.js",
  ]) {
    expect(fs.existsSync(path.join(dist, name))).toBe(false);
  }
});

test("unused optional modules are excluded from minimal output", async () => {
  const dist = path.join("examples", "hello-world", "dist");
  const entries = fs.readdirSync(dist).sort();
  // only core artifacts; no PWA/router/worker/browser optional modules
  expect(entries).toEqual(["app.js", "app.wasm", "index.html"]);
  const html = fs.readFileSync(path.join(dist, "index.html"), "utf8");
  expect(html).not.toContain("sw.js");
  expect(html).not.toContain("pwa.js");
  expect(html).not.toContain("manifest.webmanifest");
});

test("loading hints are appropriate and not excessive", async () => {
  const dist = path.join("examples", "hello-world", "dist");
  const html = fs.readFileSync(path.join(dist, "index.html"), "utf8");
  const hints = [...html.matchAll(/<link\s+[^>]*rel="(preload|prefetch|preconnect|dns-prefetch|modulepreload)"[^>]*>/g)];
  // no duplicate hints for the same resource; total kept minimal
  const keys = hints.map((m) => m[0]);
  expect(new Set(keys).size).toBe(keys.length);
  expect(keys.length).toBeLessThanOrEqual(2);
  // static content is present without relying on loading hints
  expect(html).toContain("<h1>Hello, FastUI</h1>");
});

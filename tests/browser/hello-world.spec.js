import { test, expect } from "@playwright/test";
import fs from "node:fs";
import path from "node:path";

test("static HTML is visible before WASM activation", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
  await expect(page.locator("#status")).toContainText(
    "WASM activated.",
  );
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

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

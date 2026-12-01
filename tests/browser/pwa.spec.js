import fs from "node:fs";
import path from "node:path";
import { test, expect } from "@playwright/test";

test("PWA manifest, registration, offline shell, update cleanup, and failure fallback", async ({
  browser,
  page,
}) => {
  const manifestResponse = await page.request.get("/manifest.webmanifest");
  expect(manifestResponse.ok()).toBe(true);
  expect(await manifestResponse.json()).toMatchObject({
    name: "FastUI App",
    short_name: "FastUI",
  });

  const pwaResponse = await page.request.get("/pwa.js");
  expect(pwaResponse.ok()).toBe(true);
  expect(await pwaResponse.text()).toContain("serviceWorker");

  // 1. Online install and controller activation on 127.0.0.1
  await page.goto("/");
  await expect(page.locator('link[rel="manifest"]')).toHaveAttribute(
    "href",
    "/manifest.webmanifest",
  );
  await expect(page.locator("#status")).toContainText("WASM activated.");

  await expect
    .poll(() =>
      page.evaluate(async () => {
        const reg = await navigator.serviceWorker.ready;
        return Boolean(reg.active && navigator.serviceWorker.controller);
      }),
    )
    .toBe(true);

  const initialCaches = await page.evaluate(async () => {
    const keys = await caches.keys();
    const firstKey = keys.find((key) => key.startsWith("fastui-"));
    if (!firstKey) return { keys, entries: [] };
    const cache = await caches.open(firstKey);
    const reqs = await cache.keys();
    return {
      keys,
      entries: reqs.map((req) => new URL(req.url).pathname),
    };
  });
  expect(initialCaches.keys.some((k) => k.startsWith("fastui-"))).toBe(true);
  expect(initialCaches.entries).toEqual(
    expect.arrayContaining(["/", "/index.html", "/app.js", "/app.wasm"]),
  );

  // 2. Offline reload and uncached route fallback to offline shell
  const context = page.context();
  await context.setOffline(true);
  try {
    await page.reload();
    await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
    await expect(page.locator("#status")).toContainText("WASM activated.");

    await page.goto("/offline-uncached-route");
    await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
    await expect(page.locator("#status")).toContainText("WASM activated.");
  } finally {
    await context.setOffline(false);
  }

  // 3. Update lifecycle & stale cache cleanup
  const swPath = path.join("examples", "hello-world", "dist", "sw.js");
  const originalSw = fs.readFileSync(swPath, "utf8");
  const updatedSw = originalSw.replace(
    /const CACHE_NAME = "fastui-[^"]+";/,
    'const CACHE_NAME = "fastui-vupdated0001";',
  );
  expect(updatedSw).not.toBe(originalSw);
  try {
    fs.writeFileSync(swPath, updatedSw);
    await page.goto("/");
    await Promise.all([
      page.waitForNavigation(),
      page.evaluate(async () => {
        const reg = await navigator.serviceWorker.getRegistration();
        if (reg) await reg.update();
      }),
    ]);
    await expect(page.locator("#status")).toContainText("WASM activated.");
    await expect
      .poll(() =>
        page.evaluate(async () => {
          const keys = await caches.keys();
          return keys;
        }),
      )
      .toEqual(["fastui-vupdated0001"]);
  } finally {
    fs.writeFileSync(swPath, originalSw);
  }

  // 4. Failed SW script fetch must not block UI or WASM activation
  const failContext = await browser.newContext();
  try {
    const failPage = await failContext.newPage();
    await failPage.route("**/sw.js", (route) => route.abort());
    await failPage.goto("/");
    await expect(
      failPage.getByRole("heading", { name: "Hello, FastUI" }),
    ).toBeVisible();
    await expect(failPage.locator("#status")).toContainText("WASM activated.");
  } finally {
    await failContext.close();
  }
});

test("failed cache.addAll install does not block online rendering", async ({ browser }) => {
  const swPath = path.join("examples", "hello-world", "dist", "sw.js");
  const originalSw = fs.readFileSync(swPath, "utf8");
  // inject a missing asset into APP_ASSETS so cache.addAll rejects
  const brokenSw = originalSw.replace(
    /const APP_ASSETS = \[(.*?)\];/s,
    (_m, inner) => `const APP_ASSETS = [${inner}, "/__missing_cache_asset__.wasm"];`,
  );
  expect(brokenSw).not.toBe(originalSw);

  const context = await browser.newContext();
  try {
    fs.writeFileSync(swPath, brokenSw);
    const page = await context.newPage();
    await page.goto("/");
    // online rendering + WASM activation still work without an active SW
    await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
    await expect(page.locator("#status")).toContainText("WASM activated.");

    // install failed: no active service worker; any created cache is not populated
    const state = await page.evaluate(async () => {
      const reg = await navigator.serviceWorker.getRegistration();
      const keys = await caches.keys();
      const active = Boolean(reg && reg.active);
      const fastuiKey = keys.find((k) => k.startsWith("fastui-"));
      let entries = [];
      if (fastuiKey) {
        const cache = await caches.open(fastuiKey);
        entries = (await cache.keys()).map((req) => new URL(req.url).pathname);
      }
      return { active, keys, entries };
    });
    expect(state.active).toBe(false);
    expect(state.entries).toEqual([]);
  } finally {
    fs.writeFileSync(swPath, originalSw);
    await context.close();
  }
});


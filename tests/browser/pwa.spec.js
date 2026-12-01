import { test, expect } from "@playwright/test";

test("PWA manifest and registration script are delivered", async ({ page }) => {
  const manifestResponse = await page.request.get("/manifest.webmanifest");
  expect(manifestResponse.ok()).toBe(true);
  expect(await manifestResponse.json()).toMatchObject({
    name: "FastUI App",
    short_name: "FastUI",
  });

  const pwaResponse = await page.request.get("/pwa.js");
  expect(pwaResponse.ok()).toBe(true);
  expect(await pwaResponse.text()).toContain("serviceWorker");

  await page.goto("/");
  await expect(page.locator('link[rel="manifest"]')).toHaveAttribute(
    "href",
    "./manifest.webmanifest",
  );

  await page.waitForFunction(
    async () => (await caches.keys()).some((name) => name.startsWith("fastui-")),
    null,
    { timeout: 15_000 },
  );

  await page.waitForFunction(
    async () => {
      const registrations = await navigator.serviceWorker.getRegistrations();
      return registrations.some((registration) => registration.active);
    },
    null,
    { timeout: 15_000 },
  );

  await page.waitForFunction(
    () => Boolean(navigator.serviceWorker.controller),
    null,
    { timeout: 15_000 },
  );

  await page.reload({ waitUntil: "domcontentloaded" });
  await page.waitForFunction(
    async () => {
      const cacheNames = await caches.keys();
      for (const name of cacheNames) {
        const cache = await caches.open(name);
        if (await cache.match("/index.html")) return true;
      }
      return false;
    },
    null,
    { timeout: 15_000 },
  );

  await page.context().setOffline(true);
  await page.reload({ waitUntil: "domcontentloaded" }).catch(() => {});
  await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible({
    timeout: 15_000,
  });
  await page.context().setOffline(false);
});

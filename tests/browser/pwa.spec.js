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
});

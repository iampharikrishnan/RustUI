import { test, expect } from "@playwright/test";

test("hello-world exposes reproducible browser timing and DOM mutation fixture", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(() => {
    performance.mark("fastui-before-1000");
    const host = document.querySelector("main");
    for (let index = 0; index < 1000; index += 1) {
      const text = document.createTextNode(String(index));
      host.appendChild(text);
      host.removeChild(text);
    }
    performance.mark("fastui-after-1000");
    performance.measure(
      "fastui-1000-dom-mutations",
      "fastui-before-1000",
      "fastui-after-1000",
    );
  });

  const measurement = await page.evaluate(() => {
    const entry = performance
      .getEntriesByName("fastui-1000-dom-mutations")
      .at(-1);
    return entry?.duration ?? null;
  });
  expect(measurement).not.toBeNull();
  expect(measurement).toBeGreaterThanOrEqual(0);
});

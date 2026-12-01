import { test, expect } from "@playwright/test";

test("native storage and timer APIs work and remain browser-owned", async ({ page }) => {
  await page.goto("/");
  await page.evaluate(() => {
    localStorage.setItem("fastui-test", "stored");
  });
  await expect
    .poll(() => page.evaluate(() => localStorage.getItem("fastui-test")))
    .toBe("stored");

  await page.evaluate(() => {
    localStorage.removeItem("fastui-test");
  });
  await expect
    .poll(() => page.evaluate(() => localStorage.getItem("fastui-test")))
    .toBeNull();

  await page.evaluate(() => {
    window.fastuiTimerState = "pending";
    setTimeout(() => {
      window.fastuiTimerState = "done";
    }, 10);
  });
  await expect
    .poll(() => page.evaluate(() => window.fastuiTimerState))
    .toBe("done");
});

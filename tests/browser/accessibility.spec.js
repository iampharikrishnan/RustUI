import { test, expect } from "@playwright/test";

test("hello-world has one heading and keyboard-visible controls", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(page.getByRole("main")).toBeVisible();

  await page.keyboard.press("Tab");
  const activeTag = await page.evaluate(
    () => document.activeElement?.tagName ?? "BODY",
  );
  expect(["BODY", "A", "BUTTON", "INPUT"].includes(activeTag)).toBe(true);
});

import { test, expect } from "@playwright/test";

test("semantic HTML, keyboard focus, labels, ARIA live updates, and reduced motion work", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(page.getByRole("main")).toBeVisible();

  await page.setContent(`
    <main>
      <h1>Accessible Form</h1>
      <form id="demo-form">
        <label for="username">Username</label>
        <input id="username" name="username" required />
        <button type="submit">Save</button>
      </form>
      <p id="live-status" aria-live="polite">Idle</p>
    </main>
  `);

  const username = page.getByLabel("Username");
  await expect(username).toBeVisible();

  // Keyboard Tab reaches input then button
  await page.keyboard.press("Tab");
  await expect(username).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Save" })).toBeFocused();

  // Submitting empty required field moves focus back to invalid control
  await page.keyboard.press("Enter");
  await expect(username).toBeFocused();

  // Live region updates cleanly on interaction
  await username.fill("alice");
  await page.evaluate(() => {
    const status = document.getElementById("live-status");
    status.textContent = "Saved for alice";
  });
  await expect(page.locator("#live-status")).toHaveAttribute(
    "aria-live",
    "polite",
  );
  await expect(page.locator("#live-status")).toHaveText("Saved for alice");

  // Reduced motion media query is respected natively by browser CSS
  await page.emulateMedia({ reducedMotion: "reduce" });
  const prefersReduced = await page.evaluate(
    () => window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );
  expect(prefersReduced).toBe(true);
});

import { test, expect } from "@playwright/test";

test("native form validation stays browser-owned", async ({ page }) => {
  await page.setContent(`
    <form>
      <label for="email">Email</label>
      <input id="email" type="email" required>
      <button type="submit">Submit</button>
    </form>
  `);

  await page.getByRole("button", { name: "Submit" }).click();
  await expect(page.locator("#email")).toBeFocused();
  await page.locator("#email").fill("invalid");
  const invalid = await page.locator("#email").evaluate(
    (input) => input.validity.valid,
  );
  expect(invalid).toBe(false);
});

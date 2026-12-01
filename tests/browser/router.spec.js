import { test, expect } from "@playwright/test";

test("native URL, query, hash and History navigate", async ({ page }) => {
  await page.goto("/about?lang=en#team");
  await expect(page).toHaveURL(/\/about\?lang=en#team$/);

  const location = await page.evaluate(() => ({
    pathname: window.location.pathname,
    search: window.location.search,
    hash: window.location.hash,
  }));
  expect(location).toEqual({
    pathname: "/about",
    search: "?lang=en",
    hash: "#team",
  });

  await page.evaluate(() => history.pushState({}, "", "/users/alice?tab=profile"));
  await expect(page).toHaveURL(/\/users\/alice\?tab=profile$/);
  await page.goBack();
  await expect(page).toHaveURL(/\/about\?lang=en#team$/);
});

import { test, expect } from "@playwright/test";

test("native URL, query, hash, refresh, cleanup, and History navigate", async ({
  page,
}) => {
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

  // Hard refresh at nested route keeps static HTML and WASM activation intact
  await page.reload();
  await expect(page).toHaveURL(/\/users\/alice\?tab=profile$/);
  await expect(page.getByRole("heading", { name: "Hello, FastUI" })).toBeVisible();
  await expect(page.locator("#status")).toContainText("WASM activated.");

  await page.goBack();
  await expect(page).toHaveURL(/\/about\?lang=en#team$/);

  // Popstate listener cleanup stops notifications after removal
  const popstateCalls = await page.evaluate(async () => {
    let calls = 0;
    const onPop = () => {
      calls += 1;
    };
    window.addEventListener("popstate", onPop);
    history.pushState({}, "", "/step-1");
    history.pushState({}, "", "/step-2");
    await new Promise((resolve) => {
      window.addEventListener("popstate", resolve, { once: true });
      history.back();
    });
    window.removeEventListener("popstate", onPop);
    await new Promise((resolve) => {
      window.addEventListener("popstate", resolve, { once: true });
      history.back();
    });
    return calls;
  });
  expect(popstateCalls).toBe(1);
});

import { test, expect } from "@playwright/test";

test("native storage, timers, fetch, abort, observers, and event cleanup stay browser-owned", async ({
  page,
}) => {
  await page.goto("/");

  // Storage success and removal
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

  // Timer lifecycle
  await page.evaluate(() => {
    window.fastuiTimerState = "pending";
    setTimeout(() => {
      window.fastuiTimerState = "done";
    }, 10);
  });
  await expect
    .poll(() => page.evaluate(() => window.fastuiTimerState))
    .toBe("done");

  // Fetch success, HTTP 404 error, and AbortController cancellation
  const fetchResults = await page.evaluate(async () => {
    const okRes = await fetch("/app.js");
    const okText = await okRes.text();

    const errRes = await fetch("/missing-asset.wasm");

    const controller = new AbortController();
    controller.abort();
    let abortedName = null;
    try {
      await fetch("/app.js", { signal: controller.signal });
    } catch (error) {
      abortedName = error.name;
    }

    return {
      okStatus: okRes.status,
      hasActivate: okText.includes("activate"),
      errStatus: errRes.status,
      abortedName,
    };
  });
  expect(fetchResults.okStatus).toBe(200);
  expect(fetchResults.hasActivate).toBe(true);
  expect(fetchResults.errStatus).toBe(404);
  expect(fetchResults.abortedName).toBe("AbortError");

  // MutationObserver disconnect stops future notifications
  const observerCount = await page.evaluate(async () => {
    let calls = 0;
    const host = document.createElement("div");
    document.body.appendChild(host);
    const observer = new MutationObserver(() => {
      calls += 1;
    });
    observer.observe(host, { childList: true });
    host.appendChild(document.createTextNode("first"));
    await Promise.resolve();
    observer.disconnect();
    host.appendChild(document.createTextNode("second"));
    await Promise.resolve();
    host.remove();
    return calls;
  });
  expect(observerCount).toBe(1);

  // Event listener cleanup stops future clicks
  const clickCount = await page.evaluate(() => {
    let clicks = 0;
    const button = document.createElement("button");
    const handler = () => {
      clicks += 1;
    };
    button.addEventListener("click", handler);
    button.click();
    button.removeEventListener("click", handler);
    button.click();
    return clicks;
  });
  expect(clickCount).toBe(1);
});

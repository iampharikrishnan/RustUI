import { test, expect } from "@playwright/test";
import { createServer } from "node:http";
import fs from "node:fs";
import path from "node:path";

// This spec serves the generated wasm-runtime application (built by
// `node scripts/build-wasm-app.js`) and exercises the real Rust reactive
// runtime + fastui-browser/router/worker wasm wrappers end-to-end in Chromium.

const dist = path.join("tests", "browser", "apps", "wasm-runtime", "dist");

const CONTENT_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".json": "application/json; charset=utf-8",
};

let server;
let baseURL;

test.beforeAll(async () => {
  server = createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
    const filePath = path.resolve(dist, "." + (urlPath === "/" ? "/index.html" : urlPath));
    if (!filePath.startsWith(path.resolve(dist))) {
      res.statusCode = 403;
      res.end("forbidden");
      return;
    }
    if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
      res.statusCode = 404;
      res.end("not found");
      return;
    }
    const ext = path.extname(filePath);
    res.setHeader("Content-Type", CONTENT_TYPES[ext] || "application/octet-stream");
    res.end(fs.readFileSync(filePath));
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  baseURL = `http://127.0.0.1:${server.address().port}`;
});

test.afterAll(async () => {
  await new Promise((resolve) => server.close(resolve));
});

async function openApp(page) {
  await page.goto(`${baseURL}/`);
  await page.waitForFunction(() => document.body.dataset.activated === "true", null, { timeout: 15_000 });
}

test("generated app runs the Rust reactive runtime + DOM bindings in wasm", async ({ page }) => {
  await openApp(page);
  await expect(page.locator("#wasm-status")).toHaveText("wasm-runtime-ready");

  // text binding
  await expect(page.locator("#count-value")).toHaveText("0");
  await page.click("#inc");
  await expect(page.locator("#count-value")).toHaveText("1");
  await page.click("#inc");
  await expect(page.locator("#count-value")).toHaveText("2");
  await page.click("#dec");
  await expect(page.locator("#count-value")).toHaveText("1");

  // class update + conditional region bound to the same signal
  await expect(page.locator("#class-target")).not.toHaveClass(/active/);
  await expect(page.locator("#conditional-content")).toHaveCount(0);
  await page.click("#toggle");
  await expect(page.locator("#class-target")).toHaveClass(/active/);
  await expect(page.locator("#conditional-content")).toHaveCount(1);
  await page.click("#toggle");
  await expect(page.locator("#class-target")).not.toHaveClass(/active/);
  await expect(page.locator("#conditional-content")).toHaveCount(0);

  // style update through bind_style
  const colorBefore = await page.locator("#style-target").evaluate((el) => getComputedStyle(el).color);
  await page.evaluate(() => window.fastui.set_style_value("rgb(255, 0, 0)"));
  await expect
    .poll(() => page.locator("#style-target").evaluate((el) => getComputedStyle(el).color))
    .toBe("rgb(255, 0, 0)");
  expect(colorBefore).not.toBe("rgb(255, 0, 0)");

  // attribute update through bind_attribute
  await page.evaluate(() => window.fastui.set_label("changed"));
  await expect(page.locator("#attr-target")).toHaveAttribute("data-label", "changed");
});

test("keyed list: insertion, removal, reorder preserve DOM node identity", async ({ page }) => {
  await openApp(page);

  await page.evaluate(() => {
    window.fastui.keyed_insert("a", "Alpha");
    window.fastui.keyed_insert("b", "Beta");
    window.fastui.keyed_insert("c", "Gamma");
  });
  await expect(page.locator("#keyed-list li")).toHaveCount(3);

  // stash references + markers to verify identity across updates
  await page.evaluate(() => {
    window.__nodes = {};
    for (const li of document.querySelectorAll("#keyed-list li")) {
      window.__nodes[li.dataset.key] = li;
      li.dataset.marker = `${li.dataset.key}-marked`;
    }
  });

  // --- insertion keeps existing node identity ---
  await page.evaluate(() => window.fastui.keyed_insert("d", "Delta"));
  await expect(page.locator("#keyed-list li")).toHaveCount(4);
  expect(
    await page.evaluate(
      () =>
        window.__nodes.a === document.querySelector('#keyed-list li[data-key="a"]') &&
        window.__nodes.b === document.querySelector('#keyed-list li[data-key="b"]') &&
        window.__nodes.c === document.querySelector('#keyed-list li[data-key="c"]'),
    ),
  ).toBe(true);
  // marker survives (node not recreated)
  await expect(page.locator('#keyed-list li[data-key="a"]')).toHaveAttribute("data-marker", "a-marked");

  // --- reorder keeps node identity ---
  await page.evaluate(() => window.fastui.keyed_reorder_reverse());
  await expect
    .poll(() => page.locator("#keyed-list li").first().getAttribute("data-key"))
    .toBe("d");
  expect(
    await page.evaluate(
      () =>
        window.__nodes.a === document.querySelector('#keyed-list li[data-key="a"]') &&
        window.__nodes.b === document.querySelector('#keyed-list li[data-key="b"]') &&
        window.__nodes.c === document.querySelector('#keyed-list li[data-key="c"]'),
    ),
  ).toBe(true);
  // order reversed
  const order = await page.locator("#keyed-list li").evaluateAll((els) => els.map((e) => e.dataset.key));
  expect(order).toEqual(["d", "c", "b", "a"]);

  // --- removal removes only the target node, keeps others ---
  await page.evaluate(() => window.fastui.keyed_remove("b"));
  await expect(page.locator("#keyed-list li")).toHaveCount(3);
  await expect(page.locator('#keyed-list li[data-key="b"]')).toHaveCount(0);
  expect(
    await page.evaluate(
      () =>
        window.__nodes.a === document.querySelector('#keyed-list li[data-key="a"]') &&
        window.__nodes.c === document.querySelector('#keyed-list li[data-key="c"]'),
    ),
  ).toBe(true);
});

test("fastui-browser wasm wrappers: fetch success/error/abort + storage", async ({ page }) => {
  await openApp(page);

  // fetch success through fastui-browser Request::text
  const ok = await page.evaluate(async (u) => window.fastui.fetch_ok(u), `${baseURL}/app.js`);
  expect(typeof ok).toBe("string");
  expect(ok.length).toBeGreaterThan(0);
  expect(ok).toContain("activate");

  // HTTP error path through fastui-browser
  const errMissing = await page.evaluate(async (u) => {
    try {
      await window.fastui.fetch_error(u);
      return { ok: true };
    } catch (e) {
      return { ok: false, message: String(e) };
    }
  }, `${baseURL}/__definitely_missing__`);
  expect(errMissing.ok).toBe(false);
  expect(errMissing.message).toMatch(/HTTP status 404/);

  // abort path through fastui-browser
  const aborted = await page.evaluate(async (u) => {
    try {
      await window.fastui.fetch_abort(u);
      return { ok: true };
    } catch (e) {
      return { ok: false, message: String(e) };
    }
  }, `${baseURL}/app.js`);
  expect(aborted.ok).toBe(false);

  // storage through fastui-browser
  const stored = await page.evaluate(() => window.fastui.storage_roundtrip());
  expect(stored).toBe("stored");
});

test("fastui-browser wasm wrappers: event + observer cleanup", async ({ page }) => {
  await openApp(page);

  const eventResult = await page.evaluate(() => window.fastui.event_cleanup());
  // during=1, after=1 (no double counting after listener removal) => 1 + 1*1000
  expect(eventResult).toBe(1001);

  const observerResult = await page.evaluate(() => window.fastui.observer_cleanup());
  // one mutation observed before disconnect; no new callbacks after => 1 + 1*1000
  expect(observerResult).toBe(1001);
});

test("fastui-router wasm wrapper end-to-end", async ({ page }) => {
  await openApp(page);

  // matching through the wasm wrapper
  const match = await page.evaluate(() =>
    JSON.parse(window.fastui.router_match("/users/:id", "/users/alice?x=1#frag")),
  );
  expect(match.matched).toBe(true);
  expect(match.params.id).toBe("alice");
  expect(match.hash).toBe("frag");

  const noMatch = await page.evaluate(() => JSON.parse(window.fastui.router_match("/users/:id", "/nope")));
  expect(noMatch.matched).toBe(false);

  // current location reflects real browser location
  const current = await page.evaluate(() => window.fastui.router_current());
  expect(current).toBe("/");

  // push + replace through fastui-router history integration
  await page.evaluate(() => window.fastui.router_push("/users/alice"));
  await expect.poll(() => page.evaluate(() => window.location.pathname)).toBe("/users/alice");
  await expect(page.locator("#route")).toHaveText(/\/users\/alice/);

  await page.evaluate(() => window.fastui.router_replace("/users/bob"));
  await expect.poll(() => page.evaluate(() => window.location.pathname)).toBe("/users/bob");
});

test("fastui-worker wasm wrapper end-to-end", async ({ page }) => {
  await openApp(page);

  await page.evaluate(() => window.fastui.worker_roundtrip("fastui"));
  await expect(page.locator("#worker-result")).toHaveText("FASTUI");
});

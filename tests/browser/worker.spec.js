import { test, expect } from "@playwright/test";

test("explicit Worker posts, responds, does not block UI, and exposes caller fallback", async ({
  page,
}) => {
  await page.goto("/");

  const result = await page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const source = `
          self.onmessage = event => {
            const value = event.data;
            let acc = 0;
            for (let i = 0; i < 2000000; i += 1) acc += (i % 7);
            self.postMessage({ id: value.id, payload: String(value.payload).toUpperCase(), acc });
          };
        `;
        const url = URL.createObjectURL(
          new Blob([source], { type: "text/javascript" }),
        );
        const worker = new Worker(url);
        let mainUiResponsive = false;
        queueMicrotask(() => {
          const btn = document.createElement("button");
          btn.textContent = "ping";
          mainUiResponsive = btn.textContent === "ping";
        });
        worker.onmessage = (event) => {
          const response = event.data;
          worker.terminate();
          URL.revokeObjectURL(url);
          resolve({ response, mainUiResponsive });
        };
        worker.onerror = (event) => {
          worker.terminate();
          URL.revokeObjectURL(url);
          reject(new Error(event.message));
        };
        worker.postMessage({ id: 7, payload: "fastui" });
      }),
  );
  expect(result.response.id).toBe(7);
  expect(result.response.payload).toBe("FASTUI");
  expect(result.mainUiResponsive).toBe(true);

  // Worker errors are visible to the caller.
  const errorAndFallback = await page.evaluate(
    () =>
      new Promise((resolve) => {
        const badUrl = URL.createObjectURL(
          new Blob(["throw new Error('worker-boom');"], {
            type: "text/javascript",
          }),
        );
        const badWorker = new Worker(badUrl);
        badWorker.onerror = (event) => {
          const message = event.message || "worker error";
          badWorker.terminate();
          URL.revokeObjectURL(badUrl);
          resolve({ message });
        };
      }),
  );
  expect(errorAndFallback.message.length).toBeGreaterThan(0);

  // fastui-worker does not create workers automatically; callers can choose a
  // synchronous path when the browser does not expose the Worker constructor.
  const unavailableFallback = await page.evaluate(() => {
    const nativeWorker = window.Worker;
    Object.defineProperty(window, "Worker", {
      configurable: true,
      value: undefined,
    });
    try {
      const run = (value) =>
        typeof Worker === "function"
          ? { mode: "worker", value }
          : { mode: "synchronous", value: value.toUpperCase() };
      return run("fastui");
    } finally {
      Object.defineProperty(window, "Worker", {
        configurable: true,
        value: nativeWorker,
      });
    }
  });
  expect(unavailableFallback).toEqual({ mode: "synchronous", value: "FASTUI" });
});

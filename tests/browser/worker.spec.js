import { test, expect } from "@playwright/test";

test("explicit Worker posts, responds and terminates", async ({ page }) => {
  await page.goto("/");
  const result = await page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const source = `
          self.onmessage = event => {
            const value = event.data;
            self.postMessage({ id: value.id, payload: String(value.payload).toUpperCase() });
          };
        `;
        const url = URL.createObjectURL(
          new Blob([source], { type: "text/javascript" }),
        );
        const worker = new Worker(url);
        worker.onmessage = (event) => {
          const response = event.data;
          worker.terminate();
          URL.revokeObjectURL(url);
          resolve(response);
        };
        worker.onerror = (event) => {
          worker.terminate();
          URL.revokeObjectURL(url);
          reject(new Error(event.message));
        };
        worker.postMessage({ id: 7, payload: "fastui" });
      }),
  );
  expect(result).toEqual({ id: 7, payload: "FASTUI" });
});

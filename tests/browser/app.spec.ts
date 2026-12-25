import { expect, test } from "@playwright/test";

const PAGE = `/?time=${new Date(2026, 4, 4, 14, 30).getTime()}`;

test("finds a workload and inspects its processes and history", async ({ page }) => {
  await page.goto(PAGE);
  await page.getByRole("button", { name: /^Node\.js/ }).first().click();
  await page.getByRole("button", { name: "Processes of Node.js · harbour-shop" }).click();
  await expect(page.getByRole("cell", { name: "node vitest", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Node.js · harbour-shop", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Node.js · harbour-shop" })).toBeVisible();

  const chart = page.getByRole("img", { name: /^Memory\./ });
  await chart.hover();
  await expect(page.locator(".tooltip:visible")).toContainText("GB");
});

test("the settings work with the keyboard", async ({ page }) => {
  await page.goto(PAGE);
  await page.getByRole("button", { name: "Settings" }).press("Enter");
  const dialog = page.getByRole("dialog", { name: "Settings" });
  await expect(dialog).toBeVisible();
  // The browser checks the bounds before anything is sent.
  await dialog.getByLabel("CPU use of the computer, limit in %").fill("101");
  await page.keyboard.press("Enter");
  await expect(dialog).toBeVisible();
  await dialog.getByLabel("CPU use of the computer, limit in %").fill("80");
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("button", { name: "Settings" })).toBeFocused();
});

test("updates by itself and never asks another host for anything", async ({ page }) => {
  const hosts = new Set<string>();
  page.on("request", (request) => hosts.add(new URL(request.url()).host));
  const problems: string[] = [];
  page.on("console", (message) => message.type() === "error" && problems.push(message.text()));
  page.on("pageerror", (error) => problems.push(error.message));
  await page.goto("/");
  await page.getByRole("button", { name: "Table" }).click();
  const newest = page.locator(".history-table tbody tr").first();
  const before = await newest.textContent();
  await expect(newest).not.toHaveText(before ?? "", { timeout: 6000 });
  expect([...hosts]).toEqual([new URL(page.url()).host]);
  expect(problems).toEqual([]);
});

for (const width of [1200, 640, 420]) {
  test(`fits a window ${width} pixels wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto(PAGE);
    await page.getByRole("button", { name: "Processes of Node.js · harbour-shop" }).click();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBe(0);
  });
}

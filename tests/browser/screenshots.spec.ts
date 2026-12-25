import { test } from "@playwright/test";

// A fixed moment, so that the pictures change only when the interface does.
const PAGE = `/?time=${new Date(2026, 4, 4, 14, 30).getTime()}`;

for (const scheme of ["light", "dark"] as const) {
  test(`${scheme} screenshots`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await page.goto(PAGE);
    await page.getByRole("button", { name: "Processes of Node.js · harbour-shop" }).click();
    await page.mouse.move(0, 0);
    await page.screenshot({ path: `docs/screenshots/overview-${scheme}.png`, fullPage: true });
    if (scheme === "light") {
      await page.getByRole("button", { name: "PostgreSQL", exact: true }).click();
      await page.getByRole("button", { name: "1 hour" }).click();
      await page.getByRole("button", { name: /^Databases/ }).click();
      await page.screenshot({ path: "docs/screenshots/database-history.png", fullPage: true });
      await page.getByRole("button", { name: "Settings" }).click();
      await page.screenshot({ path: "docs/screenshots/settings.png" });
    }
  });
}

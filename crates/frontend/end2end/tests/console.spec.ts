import { test, expect } from "@playwright/test";

// Use an isolated workspace with at least one top-level default config key.
const url = process.env.SUPERPOSITION_TEST_CONFIG_URL;
test.skip(!url, "Set SUPERPOSITION_TEST_CONFIG_URL to a test workspace's Default Config page");

test.describe("Console appearance", () => {
  test.use({ colorScheme: "dark" });

  test("uses the system theme until the reader chooses a different one", async ({ page }) => {
    await page.goto(url!);
    const root = page.locator("html");
    const theme = page.getByRole("button", { name: "Dark mode" });
    await expect(root).toHaveAttribute("data-theme", "dark");
    await expect(theme).toHaveAttribute("aria-pressed", "true");
    await theme.click();
    await expect(root).toHaveAttribute("data-theme", "light");
    await page.reload();
    await expect(theme).toHaveAttribute("aria-pressed", "false");
    await expect(root).toHaveAttribute("data-theme", "light");
  });

  test("collapses navigation without losing the selected section", async ({ page }) => {
    await page.goto(url!);
    const toggle = page.getByRole("button", { name: "Toggle navigation" });
    const nav = page.getByRole("navigation", { name: "Main" });
    await expect(page.getByRole("button", { name: "Filters" })).toBeEnabled();
    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-expanded", "false");
    await expect(nav.getByRole("link", { name: "Default Config" })).toBeVisible();
    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-expanded", "true");
  });

  test("keeps a draft when selecting a schema and changing theme", async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(url!);
    const create = page.getByRole("link", { name: "Create Config" });
    await page.goto(new URL((await create.getAttribute("href"))!, page.url()).href);
    await expect(page.getByRole("button", { name: "Submit" })).toBeEnabled();
    const key = page.getByLabel("Key Name");
    await key.fill("draft_key");
    await page.getByText("Choose a type template", { exact: true }).click();
    await page.getByText("Custom JSON Schema", { exact: true }).click();
    await page.getByRole("button", { name: "Dark mode" }).click();
    await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
    await expect(key).toHaveValue("draft_key");
    expect(errors).toEqual([]);
  });

  test("keeps both confirmation actions visible on a phone", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(url!);
    const key = page.locator(".config-table a.config-link:not(:has(.ri-folder-open-line))").first();
    await page.goto(new URL((await key.getAttribute("href"))!, page.url()).href);
    await page.getByRole("button", { name: "Delete", exact: true }).click();
    const dialog = page.getByRole("dialog");
    const cancel = dialog.getByRole("button", { name: "No", exact: true });
    for (const width of [390, 320]) {
      await page.setViewportSize({ width, height: 568 });
      for (const button of [dialog.getByRole("button", { name: "Yes, Delete" }), cancel]) {
        await expect(button).toBeVisible();
        const box = (await button.boundingBox())!;
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(width);
        expect(box.y + box.height).toBeLessThanOrEqual(568);
      }
    }
    await cancel.click();
    await expect(dialog).toBeHidden();
  });

  test("keeps keys, values and actions visible on narrow screens", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(url!);
    const open = page.getByRole("button", { name: "Open navigation" });
    const nav = page.getByRole("navigation", { name: "Main" });
    await expect(page.getByRole("button", { name: "Filters" })).toBeEnabled();
    await expect(nav).toBeHidden();
    await open.click();
    await expect(nav).toBeVisible();
    await expect(nav.getByRole("button", { name: "Close navigation" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(open).toBeFocused();
    await expect(nav).toBeHidden();
    for (const control of [
      page.getByRole("link", { name: "Create Config" }),
      page.getByRole("columnheader", { name: "Key", exact: true }),
      page.getByRole("columnheader", { name: "Value", exact: true }),
    ]) {
      await expect(control).toBeVisible();
      const box = await control.boundingBox();
      expect(box!.x).toBeGreaterThanOrEqual(0);
      expect(box!.x + box!.width).toBeLessThanOrEqual(390);
    }
  });
});

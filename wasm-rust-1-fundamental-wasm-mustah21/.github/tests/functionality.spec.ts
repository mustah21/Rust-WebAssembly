import { test, expect, Page, Locator } from "@playwright/test";

/**
 * Waits for WASM module to load by checking if buttons are enabled
 */
export async function waitForWasmLoad(
  page: Page,
  timeout: number = 10000,
): Promise<void> {
  await expect(page.locator("button").first()).toBeEnabled({ timeout });
  await expect(page.locator("#loading-status")).toHaveClass(/visually-hidden/);
}

test.describe("WASM Function Tests", () => {
  test.beforeEach(async ({ page }: { page: Page }) => {
    await page.goto("/");
    // Wait for WASM module to load
    await waitForWasmLoad(page);
  });

  test.describe("Add Two Numbers Function", () => {
    test("should add two positive numbers correctly", async ({
      page,
    }: {
      page: Page;
    }) => {
      await page.fill("#num1", "15");
      await page.fill("#num2", "25");

      await page.click('button:has-text("Add Numbers")');

      const result: Locator = page.locator("#add-result");
      await expect(result).toBeVisible();
      await expect(result).toHaveText("15 + 25 = 40");
      await expect(result).not.toHaveClass(/error/);
    });

    test("should handle negative numbers", async ({ page }: { page: Page }) => {
      await page.fill("#num1", "-10");
      await page.fill("#num2", "5");

      await page.click('button:has-text("Add Numbers")');

      const result: Locator = page.locator("#add-result");
      await expect(result).toBeVisible();
      await expect(result).toHaveText("-10 + 5 = -5");
    });

    test("should handle zero values", async ({ page }: { page: Page }) => {
      await page.fill("#num1", "0");
      await page.fill("#num2", "0");

      await page.click('button:has-text("Add Numbers")');

      const result: Locator = page.locator("#add-result");
      await expect(result).toBeVisible();
      await expect(result).toHaveText("0 + 0 = 0");
    });

    test("should handle large numbers", async ({ page }: { page: Page }) => {
      await page.fill("#num1", "999999");
      await page.fill("#num2", "1");

      await page.click('button:has-text("Add Numbers")');

      const result: Locator = page.locator("#add-result");
      await expect(result).toBeVisible();
      await expect(result).toHaveText("999999 + 1 = 1000000");
    });
  });

  test.describe("Greeting Function", () => {
    test("should generate greeting with default name", async ({
      page,
    }: {
      page: Page;
    }) => {
      // Default value should be "World"
      await expect(page.locator("#name")).toHaveValue("World");

      await page.click('button:has-text("Get Greeting")');

      const result: Locator = page.locator("#greet-result");
      await expect(result).toBeVisible();
      await expect(result).toContainText("Hello, World!");
    });

    test("should generate greeting with custom name", async ({
      page,
    }: {
      page: Page;
    }) => {
      await page.fill("#name", "Playwright");

      await page.click('button:has-text("Get Greeting")');

      const result: Locator = page.locator("#greet-result");
      await expect(result).toBeVisible();
      await expect(result).toContainText("Hello, Playwright!");
    });

    test("should handle empty name", async ({ page }: { page: Page }) => {
      await page.fill("#name", "");

      await page.click('button:has-text("Get Greeting")');

      const result: Locator = page.locator("#greet-result");
      await expect(result).toBeVisible();
      await expect(result).toContainText("Hello, !");
    });

    test("should handle special characters in name", async ({
      page,
    }: {
      page: Page;
    }) => {
      await page.fill("#name", "åäö!@#");

      await page.click('button:has-text("Get Greeting")');

      const result: Locator = page.locator("#greet-result");
      await expect(result).toBeVisible();
      await expect(result).toContainText("Hello, åäö!@#!");
    });
  });

});

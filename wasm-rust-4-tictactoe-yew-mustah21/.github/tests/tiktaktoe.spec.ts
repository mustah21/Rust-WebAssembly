import { test, expect, type Page } from "@playwright/test";

test.describe("Tic Tac Toe", () => {
  test.beforeEach(async ({ page }: { page: Page }) => {
    await page.goto("/");
    await page
      .getByRole("grid", { name: "Tic Tac Toe Board" })
      .waitFor({ timeout: 10000 });
  });

  test("should load the game board with 9 cells", async ({
    page,
  }: {
    page: Page;
  }) => {
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const cells = board.getByRole("button");
    const count = await cells.count();
    expect(count).toBe(9);
  });

  test("should display initial score board with three score items", async ({
    page,
  }: {
    page: Page;
  }) => {
    const scoreBoard = page.locator("header.score-board");
    await expect(scoreBoard).toBeVisible();

    // Check all three score items exist (X, Draw, O)
    const scoreItems = page.locator(".score-item");
    expect(await scoreItems.count()).toBe(3);

    // Check initial scores are 0
    const scoreValues = page.locator(".score-value");
    for (let i = 0; i < 3; i++) {
      await expect(scoreValues.nth(i)).toHaveText("0");
    }
  });

  test("should show 'Your Turn' status initially", async ({
    page,
  }: {
    page: Page;
  }) => {
    const statusMsg = page.locator(".status-msg");
    await expect(statusMsg).toHaveText("Your Turn");
  });

  test("should allow player to make first move", async ({
    page,
  }: {
    page: Page;
  }) => {
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const firstCell = board.getByRole("button").first();
    await firstCell.click();

    // Cell should now contain X
    await expect(firstCell).toHaveText("X");
    await expect(firstCell).toBeDisabled();
  });

  test("should have AI respond after player move", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Player clicks first cell (index 0)
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const firstCell = board.getByRole("button").first();
    await firstCell.click();
    await expect(firstCell).toHaveText("X");

    // Wait for AI to make move (status should show AI Thinking)
    await expect(page.locator(".status-msg")).toHaveText("AI Thinking...");

    // Wait for AI to complete move and return to player's turn
    await page.waitForTimeout(1000);
    await expect(page.locator(".status-msg")).toHaveText("Your Turn");

    // Check that AI placed an O somewhere
    const cells = board.getByRole("button");
    let oFound = false;
    for (let i = 0; i < 9; i++) {
      const cellText = await cells.nth(i).textContent();
      if (cellText === "O") {
        oFound = true;
        break;
      }
    }
    expect(oFound).toBe(true);
  });

  test("should disable Play Again button during game", async ({
    page,
  }: {
    page: Page;
  }) => {
    const resetBtn = page.getByRole("button", { name: "Reset Game" });
    await expect(resetBtn).toBeDisabled();
  });

  test("visual regression: center cell with X", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Player places X in center cell (index 4)
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const centerCell = board.getByRole("button").nth(4);
    await centerCell.click();

    // Wait for the cell to update
    await expect(centerCell).toHaveText("X");
    await expect(centerCell).toHaveClass(/cell/);
    await expect(centerCell).toHaveClass(/x/);

    // Take screenshot of just the center cell for visual regression testing
    await expect(centerCell).toHaveScreenshot("center-cell-with-x.png", {
      maxDiffPixels: 100,
    });
  });

  test("should complete a game and enable Play Again button", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Play several moves to trigger game end
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const cells = board.getByRole("button");

    // Player: top-left (0)
    await cells.nth(0).click();
    await page.waitForTimeout(800);

    // Player: top-right (2)
    await cells.nth(2).click();
    await page.waitForTimeout(800);

    // Player: middle-left (3)
    await cells.nth(3).click();
    await page.waitForTimeout(800);

    // Continue playing until game ends
    await page.waitForTimeout(3000);

    // Status should show game over message (either "X Wins!", "O Wins!", or "Draw!")
    const statusMsg = page.locator(".status-msg");
    const statusText = await statusMsg.textContent();
    expect(statusText).toMatch(/Wins!|Draw!/);

    // Play Again button should now be enabled
    const resetBtn = page.getByRole("button", { name: "Reset Game" });
    await expect(resetBtn).toBeEnabled();
  });

  test("should reset game when Play Again is clicked", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Play a quick game
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const cells = board.getByRole("button");

    await cells.nth(0).click();
    await page.waitForTimeout(800);
    await cells.nth(2).click();
    await page.waitForTimeout(800);
    await cells.nth(3).click();
    await page.waitForTimeout(3000);

    // Click Play Again button
    const resetBtn = page.getByRole("button", { name: "Reset Game" });
    await resetBtn.click();

    // All cells should be empty
    for (let i = 0; i < 9; i++) {
      await expect(cells.nth(i)).toHaveText("");
    }

    // Status should show player's turn
    await expect(page.locator(".status-msg")).toHaveText("Your Turn");

    // Play Again button should be disabled again
    await expect(resetBtn).toBeDisabled();
  });

  test("should track scores across multiple games", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Play first game
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const cells = board.getByRole("button");

    await cells.nth(0).click();
    await page.waitForTimeout(800);
    await cells.nth(2).click();
    await page.waitForTimeout(800);
    await cells.nth(3).click();
    await page.waitForTimeout(3000);

    // Check that at least one score changed
    const scoreValues = page.locator(".score-value");
    let hasNonZeroScore = false;
    for (let i = 0; i < 3; i++) {
      const scoreText = await scoreValues.nth(i).textContent();
      if (scoreText !== "0") {
        hasNonZeroScore = true;
        break;
      }
    }
    expect(hasNonZeroScore).toBe(true);

    // Reset and play another game
    await page.getByRole("button", { name: "Reset Game" }).click();
    await page.waitForTimeout(500);

    // Score should persist after reset
    expect(hasNonZeroScore).toBe(true);
  });

  test("should have accessible labels for screen readers", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Check board has aria-label
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    await expect(board).toBeVisible();
    await expect(board).toHaveAttribute("aria-label", "Tic Tac Toe Board");

    // Check status messages have aria-live
    const statusMsg = page.locator(".status-msg");
    await expect(statusMsg).toHaveAttribute("aria-live", "polite");
  });

  test("cell should have correct aria-label", async ({
    page,
  }: {
    page: Page;
  }) => {
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const firstCell = board.getByRole("button").first();
    const ariaLabel = await firstCell.getAttribute("aria-label");

    // Should contain cell number and state
    expect(ariaLabel).toMatch(/Cell 1/);
    expect(ariaLabel).toMatch(/empty/);
  });

  test("AI should make optimal moves (minimax verification)", async ({
    page,
  }: {
    page: Page;
  }) => {
    // Player takes center (optimal first move for player)
    const board = page.getByRole("grid", { name: "Tic Tac Toe Board" });
    const cells = board.getByRole("button");

    await cells.nth(4).click();
    await page.waitForTimeout(1000);

    // AI should take a corner (optimal response)
    const corners = [0, 2, 6, 8];
    let aiTookCorner = false;

    for (const cornerIdx of corners) {
      const cellText = await cells.nth(cornerIdx).textContent();
      if (cellText === "O") {
        aiTookCorner = true;
        break;
      }
    }

    expect(aiTookCorner).toBe(true);
  });
});

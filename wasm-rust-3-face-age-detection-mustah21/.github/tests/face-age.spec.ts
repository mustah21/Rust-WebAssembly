import { test, expect } from '@playwright/test';
import path from 'node:path';

const BASE_URL = '/';

const test_images = [
    path.join(__dirname, 'faizi-sheikh-vEp4D-vlQZc-unsplash.jpg'),
    path.join(__dirname, 'michael-dam-mEZ3PoFGs_k-unsplash.jpg')
];

test.describe('Face Age Detection', () => {
    test.beforeEach(async ({ page }) => {
        await page.goto(BASE_URL);
        await page.waitForLoadState('networkidle', { timeout: 15000 });
    });

    test('should load the application with correct page structure', async ({ page }) => {
        // Check header
        const header = page.locator('header');
        await expect(header).toBeVisible();
        await expect(header.locator('h1')).toHaveText('Assignment 3: Face Age Detection');
        
        // Check main content
        const main = page.locator('main');
        await expect(main).toBeVisible();
    });

    test('should display upload area with correct elements', async ({ page }) => {
        // Check upload area
        const uploadArea = page.locator('#uploadArea');
        await expect(uploadArea).toBeVisible();
        await expect(uploadArea).toHaveAttribute('role', 'button');
        
        // Check upload button
        const uploadBtn = page.locator('#uploadBtn');
        await expect(uploadBtn).toBeVisible();
        await expect(uploadBtn).toHaveText('Choose File');
        
        // Check file input exists
        const fileInput = page.locator('#fileInput');
        await expect(fileInput).toBeAttached();
        await expect(fileInput).toHaveAttribute('accept', 'image/png,image/jpeg,image/webp');
    });

    test('should display canvas with correct dimensions', async ({ page }) => {
        const canvas = page.locator('#canvas');
        await expect(canvas).toBeAttached();
        
        // Check canvas dimensions
        const width = await canvas.getAttribute('width');
        const height = await canvas.getAttribute('height');
        expect(width).toBe('640');
        expect(height).toBe('640');
    });

    test('should display status message', async ({ page }) => {
        const status = page.locator('#status');
        await expect(status).toBeVisible();
        
        // Should show either loading or ready status
        const statusText = await status.textContent();
        expect(statusText).toBeTruthy();
    });

    test('should have accessible upload area', async ({ page }) => {
        const uploadArea = page.locator('#uploadArea');
        
        // Check tabindex for keyboard navigation
        const tabindex = await uploadArea.getAttribute('tabindex');
        expect(tabindex).toBe('0');
        
        // Check aria-label
        const ariaLabel = await uploadArea.getAttribute('aria-label');
        expect(ariaLabel).toBe('Upload image file');
    });

    test('canvas should be initially hidden', async ({ page }) => {
        const canvasSection = page.locator('#canvasSection');
        await expect(canvasSection).toHaveClass(/hidden/);
    });

    test('upload button should open file dialog on click', async ({ page }) => {
        const uploadBtn = page.locator('#uploadBtn');
        const fileInput = page.locator('#fileInput');
        const status = page.locator('#status');
        
        // Wait for app to be fully initialized
        await expect(status).not.toContainText('Loading WASM module...', { timeout: 60000 });
        
        // Verify button is clickable
        await expect(uploadBtn).toBeEnabled();
        
        // Set up file chooser listener before clicking
        const fileChooserPromise = page.waitForEvent('filechooser', { timeout: 10000 });
        await uploadBtn.click();
        
        const fileChooser = await fileChooserPromise;
        expect(fileChooser).toBeTruthy();
    });

    test('should respond to keyboard navigation on upload area', async ({ page }) => {
        const uploadArea = page.locator('#uploadArea');
        
        // Focus the upload area
        await uploadArea.focus();
        
        // Verify it's focused
        const isFocused = await page.evaluate(() => {
            return document.activeElement?.id === 'uploadArea';
        });
        expect(isFocused).toBeTruthy();
    });

    test('should have proper HTML semantics', async ({ page }) => {
        // Check for semantic HTML elements
        await expect(page.locator('header')).toBeVisible();
        await expect(page.locator('main')).toBeVisible();
        await expect(page.locator('section')).toHaveCount(2); // upload and canvas sections
        
        // Check canvas has aria-label
        const canvas = page.locator('#canvas');
        const canvasAriaLabel = await canvas.getAttribute('aria-label');
        expect(canvasAriaLabel).toBe('Detection results canvas');
    });
});

test.describe('Face Age Detection - Visual Regression', () => {
    test.beforeEach(async ({ page }) => {
        await page.goto(BASE_URL);
        await page.waitForLoadState('networkidle', { timeout: 15000 });
        
        // Wait for model to load - ONNX model is large and may take time
        const status = page.locator('#status');
        await expect(status).toContainText(/Ready|ready/, { timeout: 60000 });
    });

    test('should detect face in black and white portrait - visual regression', async ({ page }) => {
        test.setTimeout(120000); // Increase timeout for model loading and inference
        
        const fileInput = page.locator('#fileInput');
        const canvasSection = page.locator('#canvasSection');
        const canvas = page.locator('#canvas');
        const status = page.locator('#status');

        // Upload the first test image
        await fileInput.setInputFiles(test_images[0]);

        // Wait for processing to complete - detection can be slow
        await expect(status).toContainText(/Detected|face/, { timeout: 30000 });

        // Wait for canvas to be visible
        await expect(canvasSection).not.toHaveClass(/hidden/);
        await expect(canvas).toBeVisible();

        // Wait a moment for rendering to complete
        await page.waitForTimeout(500);

        // Take visual regression screenshot
        await expect(canvas).toHaveScreenshot('face-detection-man-checkerboard.png', {
            maxDiffPixels: 100,
        });
    });

    test('should detect face in color portrait - visual regression', async ({ page }) => {
        test.setTimeout(120000); // Increase timeout for model loading and inference
        
        const fileInput = page.locator('#fileInput');
        const canvasSection = page.locator('#canvasSection');
        const canvas = page.locator('#canvas');
        const status = page.locator('#status');

        // Upload the second test image
        await fileInput.setInputFiles(test_images[1]);

        // Wait for processing to complete - detection can be slow
        await expect(status).toContainText(/Detected|face/, { timeout: 30000 });

        // Wait for canvas to be visible
        await expect(canvasSection).not.toHaveClass(/hidden/);
        await expect(canvas).toBeVisible();

        // Wait a moment for rendering to complete
        await page.waitForTimeout(500);

        // Take visual regression screenshot
        await expect(canvas).toHaveScreenshot('face-detection-woman-red-top.png', {
            maxDiffPixels: 100,
        });
    });
});

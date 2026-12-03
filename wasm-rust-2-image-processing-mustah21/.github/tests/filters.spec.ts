import { test, expect } from '@playwright/test';

const TEST_IMAGE_URL = 'https://github.blog/wp-content/uploads/2026/01/01_Memory_generation-Blog-1200x630_15-12-25_1.jpg';
const BASE_URL = '/';

test.describe('Image Filter Application', () => {
    test.beforeEach(async ({ page }) => {
        await page.goto(BASE_URL);
        await page.waitForSelector('main.main-content', { timeout: 10000 });
    });

    test('should load the application and display all filter buttons', async ({ page }) => {
        const filterButtons = await page.locator('button[data-filter]');
        const count = await filterButtons.count();
        expect(count).toBe(9);

        const expectedFilters = [
            'Original',
            'Grayscale',
            'Sepia',
            'Blur',
            'Sharpen',
            'Brightness',
            'Contrast',
            'Invert',
            'Edge Detection'
        ];

        for (const filter of expectedFilters) {
            await expect(filterButtons.filter({ hasText: filter })).toBeVisible();
        }
    });

    test('filter buttons should be disabled until image is loaded', async ({ page }) => {
        // All filter buttons should be disabled initially
        const filterButtons = await page.locator('button[data-filter]');
        const count = await filterButtons.count();

        for (let i = 0; i < count; i++) {
            const btn = filterButtons.nth(i);
            await expect(btn).toBeDisabled();
        }
    });

    test('should not apply filter when image is not loaded', async ({ page }) => {
        const grayscaleBtn = page.locator('.filter-btn').filter({ hasText: 'Grayscale' });
        
        // Try to click grayscale button while disabled
        await expect(grayscaleBtn).toBeDisabled();
        
        // Verify no images are displayed
        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(0);
    });

    test('should load image from URL', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();

        // Wait for images to appear
        await page.waitForSelector('.image-container .image-preview img', { timeout: 10000 });
        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBeGreaterThan(0);
    });

    test('filter buttons should be enabled after image is loaded', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();

        // Wait for images to appear
        await page.waitForSelector('.image-container .image-preview img', { timeout: 10000 });

        // All filter buttons should now be enabled
        const filterButtons = await page.locator('.filter-btn');
        const count = await filterButtons.count();

        for (let i = 0; i < count; i++) {
            const btn = filterButtons.nth(i);
            await expect(btn).toBeEnabled();
        }
    });

    test('should apply grayscale filter', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const grayscaleBtn = page.locator('.filter-btn').filter({ hasText: 'Grayscale' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await grayscaleBtn.click();
        await page.waitForTimeout(500);

        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2); // Original + filtered
        const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('grayscale-filter-applied.png');
    });

    test('should apply sepia filter', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const sepiaBtn = page.locator('.filter-btn').filter({ hasText: 'Sepia' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await sepiaBtn.click();
        await page.waitForTimeout(500);

        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);

        const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('sepia-filter-applied.png');
    });

    test('should apply blur filter with adjustable radius', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const blurBtn = page.locator('.filter-btn').filter({ hasText: 'Blur' });
        const blurRadius = page.locator('#blurRadius');
        const blurValue = page.locator('#blurValue');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        // Check default blur value
        await expect(blurValue).toContainText('5');

        // Apply blur filter with default radius
        await blurBtn.click();
        await page.waitForTimeout(500);

        let images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        let filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('blur-filter-radius-5.png');

        // Increase blur radius and verify screenshot changes
        await blurRadius.evaluate((el: any) => { el.value = '15'; el.dispatchEvent(new Event('input', { bubbles: true })); });
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        await expect(blurValue).toContainText('15');
        filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('blur-filter-radius-15.png');
    });

    test('should apply sharpen filter', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const sharpenBtn = page.locator('.filter-btn').filter({ hasText: 'Sharpen' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await sharpenBtn.click();
        await page.waitForTimeout(500);

        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('sharpen-filter-applied.png');
    });

    test('should apply brightness adjustment', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const brightnessBtn = page.locator('.filter-btn').filter({ hasText: 'Brightness' });
        const brightnessSlider = page.locator('#brightnessValue');
        const brightnessDisplay = page.locator('#brightnessValueDisplay');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        // Check default brightness value
        await expect(brightnessDisplay).toContainText('0');

        // Apply brightness filter
        await brightnessBtn.click();
        await page.waitForTimeout(500);

        let images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);

        // Increase brightness and take screenshot
        await brightnessSlider.evaluate((el: any) => { el.value = '60'; el.dispatchEvent(new Event('input', { bubbles: true })); });
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        await expect(brightnessDisplay).toContainText('60');
        let filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('brightness-increased-60.png');

        // Decrease brightness and take screenshot
        await brightnessSlider.evaluate((el: any) => { el.value = '-60'; el.dispatchEvent(new Event('input', { bubbles: true })); });
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        await expect(brightnessDisplay).toContainText('-60');
        filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('brightness-decreased-60.png');
    });

    test('should apply contrast adjustment', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const contrastBtn = page.locator('.filter-btn').filter({ hasText: 'Contrast' });
        const contrastSlider = page.locator('#contrastValue');
        const contrastDisplay = page.locator('#contrastValueDisplay');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        // Check default contrast value
        await expect(contrastDisplay).toContainText('1.0');

        // Apply contrast filter
        await contrastBtn.click();
        await page.waitForTimeout(500);

        let images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);

        // Increase contrast and take screenshot
        await contrastSlider.evaluate((el: any) => { el.value = '2.5'; el.dispatchEvent(new Event('input', { bubbles: true })); });
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        await expect(contrastDisplay).toContainText('2.5');
        let filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('contrast-increased-2.5.png');

        // Decrease contrast and take screenshot
        await contrastSlider.evaluate((el: any) => { el.value = '0.4'; el.dispatchEvent(new Event('input', { bubbles: true })); });
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        await expect(contrastDisplay).toContainText('0.4');
        filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('contrast-decreased-0.4.png');
    });

    test('should apply invert filter', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const invertBtn = page.locator('.filter-btn').filter({ hasText: 'Invert' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await invertBtn.click();
        await page.waitForTimeout(500);

        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('invert-filter-applied.png');
    });

    test('should apply edge detection filter', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const edgeBtn = page.locator('.filter-btn').filter({ hasText: 'Edge Detection' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await edgeBtn.click();
        await page.waitForTimeout(500);

        const images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);
        const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
        await expect(filteredImage).toHaveScreenshot('edge-detection-filter-applied.png');
    });

    test('should switch between filters', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        const filters = ['Grayscale', 'Sepia', 'Sharpen', 'Invert'];

        for (const filter of filters) {
            const filterBtn = page.locator('.filter-btn').filter({ hasText: filter });
            await filterBtn.click();
            await page.waitForTimeout(500);

            const images = await page.locator('.image-container .image-preview img');
            expect(await images.count()).toBe(2);
        }
    });

    test('should show original image when original button is clicked', async ({ page }) => {
        const urlInput = page.locator('#urlInput');
        const loadBtn = page.locator('#urlLoadBtn');
        const grayscaleBtn = page.locator('.filter-btn').filter({ hasText: 'Grayscale' });
        const originalBtn = page.locator('.filter-btn').filter({ hasText: 'Original' });

        await urlInput.fill(TEST_IMAGE_URL);
        await loadBtn.click();
        await page.waitForSelector('.image-container .image-preview img');

        await grayscaleBtn.click();
        await page.waitForTimeout(500);

        let images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(2);

        await originalBtn.click();
        await page.waitForTimeout(500);

        images = await page.locator('.image-container .image-preview img');
        expect(await images.count()).toBe(1);
    });

    test.describe('Visual Regression Tests', () => {
        test('original image should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            const originalImage = page.locator('.image-preview[data-key="original"] img');
            await expect(originalImage).toHaveScreenshot('original-image.png', {
                maxDiffPixels: 100
            });
        });

        test('grayscale filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const grayscaleBtn = page.locator('.filter-btn').filter({ hasText: 'Grayscale' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await grayscaleBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('grayscale-filter.png', {
                maxDiffPixels: 100
            });
        });

        test('sepia filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const sepiaBtn = page.locator('.filter-btn').filter({ hasText: 'Sepia' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await sepiaBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('sepia-filter.png', {
                maxDiffPixels: 100
            });
        });

        test('blur filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const blurBtn = page.locator('.filter-btn').filter({ hasText: 'Blur' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await blurBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('blur-filter.png', {
                maxDiffPixels: 100
            });
        });

        test('sharpen filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const sharpenBtn = page.locator('.filter-btn').filter({ hasText: 'Sharpen' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await sharpenBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('sharpen-filter.png', {
                maxDiffPixels: 100
            });
        });

        test('brightness increase should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const brightnessBtn = page.locator('.filter-btn').filter({ hasText: 'Brightness' });
            const brightnessSlider = page.locator('#brightnessValue');

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await brightnessBtn.click();
            await brightnessSlider.evaluate((el: any) => { el.value = '80'; el.dispatchEvent(new Event('input', { bubbles: true })); });
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('brightness-increase.png', {
                maxDiffPixels: 100
            });
        });

        test('contrast increase should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const contrastBtn = page.locator('.filter-btn').filter({ hasText: 'Contrast' });
            const contrastSlider = page.locator('#contrastValue');

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await contrastBtn.click();
            await contrastSlider.evaluate((el: any) => { el.value = '2.5'; el.dispatchEvent(new Event('input', { bubbles: true })); });
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('contrast-increase.png', {
                maxDiffPixels: 100
            });
        });

        test('invert filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const invertBtn = page.locator('.filter-btn').filter({ hasText: 'Invert' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await invertBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('invert-filter.png', {
                maxDiffPixels: 100
            });
        });

        test('edge detection filter should match snapshot', async ({ page }) => {
            const urlInput = page.locator('#urlInput');
            const loadBtn = page.locator('#urlLoadBtn');
            const edgeBtn = page.locator('.filter-btn').filter({ hasText: 'Edge Detection' });

            await urlInput.fill(TEST_IMAGE_URL);
            await loadBtn.click();
            await page.waitForSelector('.image-container .image-preview img');

            await edgeBtn.click();
            await page.waitForTimeout(500);

            const filteredImage = page.locator('.image-preview[data-key="filtered"] img');
            await expect(filteredImage).toHaveScreenshot('edge-detection.png', {
                maxDiffPixels: 100
            });
        });
    });
});

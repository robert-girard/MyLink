import { expect, test } from '@playwright/test';

test('Vite application is reachable', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('#root')).toBeVisible();
});

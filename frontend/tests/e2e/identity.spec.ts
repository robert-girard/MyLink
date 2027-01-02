import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';

const operator = { name: 'operator', password: 'synthetic operator password' };
const headers = { 'X-MyLink': '1' };
const sender = { name: 'alex', password: 'temporary password' };

async function layout(page: Page) {
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  for (const target of await page.locator('input:visible,button:visible,nav a:visible').all()) {
    const box = await target.boundingBox();
    expect(box?.height).toBeGreaterThanOrEqual(44);
    expect(box?.width).toBeGreaterThanOrEqual(44);
  }
}

async function menu(page: Page) {
  if (page.viewportSize()!.width < 1024) {
    const button = page.getByRole('button', { name: 'Menu', exact: true });
    await button.focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('button', { name: 'Close menu' })).toHaveAttribute('aria-expanded', 'true');
    await page.keyboard.press('Tab');
    await page.keyboard.press('Escape');
    await expect(button).toBeFocused();
    await button.click();
  }
}

test('sign in with a short viewport, navigate as root and revoke the cookie', async ({ page }) => {
  await page.goto('/');
  const size = page.viewportSize()!;
  const account = page.getByRole('textbox', { name: /Account name/ });
  const password = page.getByLabel(/^Password/);
  await account.fill(operator.name);
  await expect(account).toHaveAttribute('autocomplete', 'username');
  await page.keyboard.press('Tab');
  await expect(password).toBeFocused();
  await expect(password).toHaveAttribute('autocomplete', 'current-password');
  await password.fill(operator.password);
  await page.setViewportSize({ width: size.width, height: 300 });
  await expect(password).toBeInViewport({ ratio: 1 });
  await expect(password).toHaveValue(operator.password);
  await layout(page);
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.setViewportSize(size);
  await expect(page.getByRole('heading', { name: 'Share', exact: true })).toBeVisible();
  await menu(page);
  await layout(page);
  await page.getByRole('link', { name: 'Accounts' }).click();
  await expect(page.getByRole('heading', { name: 'Accounts' })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Accounts' })).toBeVisible();
  await menu(page);
  await expect(page.getByRole('link', { name: 'Accounts' })).toHaveAttribute('aria-current', 'page');
  await page.getByRole('button', { name: 'Sign out' }).click();
  await expect(page.getByRole('heading', { name: 'Sign in' })).toBeVisible();
  expect((await page.request.get('/api/session')).status()).toBe(401);
});

test('temporary sign-in survives reload and replacement unlocks sender routes only', async ({ page, request }) => {
  expect((await request.post('/api/login', { headers, data: operator })).status()).toBe(200);
  expect((await request.post('/api/accounts', { headers, data: sender })).status()).toBe(201);
  await page.goto('/#accounts');
  await page.getByLabel(/^Account name/).fill(sender.name);
  await page.getByLabel(/^Password/).fill(sender.password);
  await page.getByRole('button', { name: 'Sign in' }).click();
  await expect(page.getByRole('heading', { name: 'Change password' })).toBeVisible();
  await page.reload();
  const first = page.getByLabel(/^New password/);
  const second = page.getByLabel(/^Confirm password/);
  await expect(first).toHaveAttribute('autocomplete', 'new-password');
  await expect(page.getByRole('navigation')).toHaveCount(0);
  expect((await page.request.get('/api/accounts')).status()).toBe(403);
  await first.fill(sender.password);
  await second.fill(sender.password);
  await second.press('Enter');
  await expect(first).toHaveAttribute('aria-invalid', 'true');
  await expect(first).toBeFocused();
  await first.fill('permanent password');
  await second.fill('permanent password');
  const size = page.viewportSize()!;
  await page.setViewportSize({ width: 1120, height: 206 });
  await expect(second).toBeFocused();
  await expect(second).toBeInViewport({ ratio: 1 });
  await expect(first).toHaveValue('permanent password');
  await expect(second).toHaveValue('permanent password');
  await page.setViewportSize(size);
  await layout(page);
  const replacement = page.waitForResponse('**/api/password');
  await second.press('Enter');
  expect((await replacement).status()).toBe(200);
  await expect(page.getByRole('heading', { name: 'Share', exact: true })).toBeVisible();
  await menu(page);
  await expect(page.getByRole('link', { name: 'Accounts' })).toHaveCount(0);
  await page.getByRole('link', { name: 'My shares' }).click();
  await expect(page.getByRole('heading', { name: 'My shares' })).toBeVisible();
  expect((await page.request.get('/api/accounts')).status()).toBe(403);
});

test('restore a four-second delay halfway through and enable at zero', async ({ page, server }) => {
  const bad = { ...operator, password: 'wrong' };
  for (const seconds of [1, 2]) {
    expect((await page.request.post('/api/login', { headers, data: bad })).status()).toBe(429);
    await server.advance(seconds * 1000);
  }
  await page.clock.install({ time: new Date('2026-01-01T00:00:00Z') });
  await page.clock.pauseAt(new Date('2026-01-01T00:01:00Z'));
  await page.goto('/');
  await page.getByLabel(/^Account name/).fill(operator.name);
  await page.getByLabel(/^Password/).fill(bad.password);
  await page.getByLabel(/^Password/).press('Enter');
  const timer = page.getByRole('timer');
  const submit = page.getByRole('button', { name: 'Sign in' });
  for (const seconds of [4, 3, 2, 1]) {
    if (seconds === 2) {
      await page.reload();
      await expect(page.getByLabel(/^Password/)).toHaveValue('');
      await expect(page.getByLabel(/^Account name/)).toHaveValue(operator.name);
      expect((await page.request.post('/api/login', { headers, data: operator })).status()).toBe(429);
    }
    await expect(timer).toHaveText('00:0' + seconds);
    await expect(submit).toBeDisabled();
    await server.advance(1000);
    await page.clock.runFor(1000);
  }
  await expect(timer).toHaveText('00:00');
  await expect(submit).toBeEnabled();
  await page.getByLabel(/^Password/).fill(operator.password);
  await page.getByLabel(/^Password/).press('Enter');
  await expect(page.getByRole('heading', { name: 'Share', exact: true })).toBeVisible();
});

import { expect, test } from './fixtures';

test('Axum serves the React application and a healthy SQLite API', async ({ page, server }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Sign in' })).toBeVisible();
  const health = await page.evaluate(async () => {
    const response = await fetch('/api/health');
    return { status: response.status, body: await response.json() };
  });
  expect(health).toEqual({ status: 200, body: { status: 'ok', database: 'ok' } });

  const start = await server.advance(0);
  expect(await server.advance(60_000)).toBe(start + 60_000);
});

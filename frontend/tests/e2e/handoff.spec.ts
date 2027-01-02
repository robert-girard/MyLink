import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';

const file = { name: 'NorthBridgeInspectionEngineeringReportAndPhotographsDecember.pdf',
  mimeType: 'application/pdf', buffer: Buffer.from('synthetic') };
const headers = { 'X-MyLink': '1' };
const account = { name: 'operator', password: 'synthetic operator password' };

async function signIn(page: Page) {
  expect((await page.request.post('/api/login', { headers, data: account })).ok()).toBe(true);
  await page.goto('/');
  await expect(page.getByRole('button', { name: /Select file/ })).toBeVisible();
}

async function published(page: Page) {
  const url = page.getByText(/^https?:\/\//);
  await expect(url).toBeVisible();
  const link = await url.innerText();
  expect(new URL(link).pathname).toMatch(/^\/[a-z]+(-[a-z]+){2,4}$/);
  const id = await page.getByText(/^[a-f0-9]{64}$/).innerText();
  expect(link).not.toContain(id);
  return { link, id };
}

test('select, validate, copy and open a protected link in an anonymous browser', async ({ page, browser, server }) => {
  const reference = 'R'.repeat(100);
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'share', { value: async (data: ShareData) => {
      sessionStorage.setItem('shared', JSON.stringify(data));
    } });
    Object.defineProperty(navigator, 'clipboard', { value: {
      writeText: async (value: string) => { sessionStorage.setItem('copied', value); },
    } });
  });
  await signIn(page);
  const requests: string[] = [];
  page.on('request', request => {
    if (request.method() === 'POST') requests.push(request.url());
  });
  const [picker] = await Promise.all([
    page.waitForEvent('filechooser'), page.getByRole('button', { name: /Select file/ }).click(),
  ]);
  await picker.setFiles(file);
  await expect(page.getByText(file.name)).toBeVisible();
  await expect(page.getByText('No estimate available')).toBeVisible();
  const label = page.getByLabel(/Private reference/);
  await label.fill(reference + 'x');
  await expect(label).toHaveAttribute('aria-invalid', 'true');
  await label.fill(reference);
  await page.getByLabel(/^Password/).fill('synthetic secret');
  const confirm = page.getByLabel(/^Confirm password/);
  await confirm.fill('different');
  const send = page.getByRole('button', { name: 'Share', exact: true });
  await expect(send).toBeDisabled();
  await confirm.fill('synthetic secret');
  await page.getByLabel('Link lifetime').selectOption('900');
  const size = page.viewportSize()!;
  await page.setViewportSize({ width: size.height, height: size.width });
  await expect(label).toHaveValue(reference);
  await expect(confirm).toHaveValue('synthetic secret');
  await page.setViewportSize(size);
  expect(requests).toHaveLength(0);
  await send.click();
  const { id, link } = await published(page);
  expect(requests).toHaveLength(1);
  await page.getByRole('button', { name: 'Copy link' }).click();
  await expect(page.getByText('Link copied')).toBeVisible();
  expect(await page.evaluate(() => sessionStorage.getItem('copied'))).toBe(link);
  await page.getByRole('button', { name: 'Share link' }).click();
  expect(await page.evaluate(() => sessionStorage.getItem('shared'))).toBe(JSON.stringify({ url: link }));
  const owner = await (await page.request.get('/api/shares/' + id)).json();
  expect(owner.reference).toBe(reference);
  expect(owner.expires_ms - owner.available_ms).toBe(900000);

  const recipient = await browser.newPage({ viewport: size });
  try {
    const preview = await recipient.request.get(link);
    expect(preview.ok()).toBe(true);
    expect(preview.headers()['referrer-policy']).toBe('no-referrer');
    const route = new URL(link).pathname;
    const endpoint = server.url + '/api/receive' + route;
    for (const response of [preview, await recipient.request.get(endpoint)]) {
      const content = JSON.stringify(response.headers()) + await response.text();
      for (const forbidden of [file.name, id, reference, 'synthetic secret']) expect(content).not.toContain(forbidden);
    }
    await recipient.goto(link);
    await expect(recipient.getByText(file.name)).toHaveCount(0);
    await expect(recipient).toHaveTitle('Receive a file · MyLink');
    await recipient.getByLabel(/^Password/).fill('synthetic secret');
    await recipient.getByRole('button', { name: 'Unlock' }).click();
    await expect(recipient.getByText(file.name)).toBeVisible();
    await recipient.reload();
    await expect(recipient.getByText(file.name)).toBeVisible();
    await expect(recipient.getByRole('button', { name: 'Download' })).toBeDisabled();
    const details = await (await recipient.request.get(endpoint)).json();
    expect(details.file).toEqual({ name: file.name, size: file.buffer.length });
    expect(JSON.stringify(details)).not.toContain(id);
    expect(JSON.stringify(details)).not.toContain(reference);
    expect((await (await page.request.get(endpoint)).json()).state).toBe('protected');
    await server.advance(900000);
    await recipient.reload();
    await expect(recipient.getByText('This link is unavailable.')).toBeVisible();
    await expect(recipient.getByText(file.name)).toHaveCount(0);
  } finally {
    await recipient.close();
  }
});

test('drop, cancel during transfer, reuse capacity and open a public link', async ({ page }) => {
  await signIn(page);
  const settings = await (await page.request.get('/api/storage/settings')).json();
  const change = await page.request.put('/api/storage/settings', { headers, data: { ...settings, global_slots: 1 } });
  expect(change.ok()).toBe(true);
  const drop = page.getByRole('button', { name: /Select file/ });
  for (const count of [2, 1]) {
    const dataTransfer = await page.evaluateHandle(({ count, name }) => {
      const data = new DataTransfer();
      for (let i = 0; i < count; i++) data.items.add(new File(['synthetic'], name));
      return data;
    }, { count, name: file.name });
    await drop.dispatchEvent('drop', { dataTransfer });
    if (count === 2) await expect(page.getByText('Select one file at a time.')).toBeVisible();
  }
  await expect(page.getByText(file.name)).toBeVisible();
  const send = page.getByRole('button', { name: 'Share', exact: true });
  const gate = Promise.withResolvers<void>();
  await page.route('**/api/uploads/*', async route => {
    if (route.request().method() === 'PUT') {
      await gate.promise;
      await route.abort();
    } else await route.continue();
  });
  const put = page.waitForRequest(request => request.method() === 'PUT');
  await send.click();
  await put;
  const cancel = page.getByRole('button', { name: 'Cancel upload' });
  await expect(page.getByRole('progressbar')).toBeInViewport();
  await expect(cancel).toBeInViewport({ ratio: 1 });
  const size = page.viewportSize()!;
  await page.setViewportSize({ width: size.height, height: size.width });
  await expect(cancel).toBeVisible();
  await page.setViewportSize(size);
  const stopped = page.waitForResponse(r => r.request().method() === 'DELETE');
  await cancel.click();
  expect((await stopped).status()).toBe(204);
  gate.resolve();
  await expect(page.getByText(/Upload canceled/)).toBeVisible();
  await expect(page.getByText('Link ready')).toHaveCount(0);
  await page.unrouteAll();
  await send.click();
  const { link } = await published(page);
  await page.getByRole('button', { name: 'Share another file' }).click();
  await page.locator('input[type=file]').setInputFiles(file);
  await send.click();
  await expect(page.getByText('The installation has reached its limit of 1 active share.')).toBeVisible();
  await page.goto(link);
  await expect(page.getByText(file.name)).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
  await expect(page.getByLabel(/^Password/)).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test('recipient delay survives reload and enables retry at zero', async ({ page, server }) => {
  await signIn(page);
  const request = page.request;
  const password = 'synthetic secret';
  const slot = await request.post('/api/uploads', { headers, data: { file_name: file.name, bytes: file.buffer.length, password } });
  const put = await request.put('/api/uploads/' + (await slot.json()).upload_id, { headers, data: file.buffer });
  const { route } = await put.json();
  const endpoint = '/api/receive' + route;
  for (const seconds of [1, 2]) {
    const wrong = await request.post(endpoint, { headers, data: { password: 'wrong' } });
    expect(wrong.status()).toBe(429);
    await server.advance(seconds * 1000);
  }
  await page.clock.install({ time: new Date('2026-01-01T00:00:00Z') });
  await page.clock.pauseAt(new Date('2026-01-01T00:01:00Z'));
  await page.goto(route);
  const field = page.getByLabel(/^Password/);
  await field.fill('wrong');
  await field.press('Enter');
  const button = page.getByRole('button', { name: 'Unlock' });
  for (const seconds of [4, 3, 2, 1]) {
    if (seconds === 2) {
      await page.reload();
      expect((await request.post(endpoint, { headers, data: { password } })).status()).toBe(429);
    }
    await expect(page.getByRole('timer')).toHaveText('00:0' + seconds);
    await expect(button).toBeDisabled();
    await server.advance(1000);
    await page.clock.runFor(1000);
  }
  await expect(button).toBeEnabled();
  await field.fill(password);
  await button.click();
  await expect(page.getByText(file.name)).toBeVisible();
});

test('cancel while the committed publication response is in flight', async ({ page }) => {
  await signIn(page);
  await page.locator('input[type=file]').setInputFiles(file);
  const committed = Promise.withResolvers<string>();
  const release = Promise.withResolvers<void>();
  await page.route('**/api/uploads/*', async route => {
    if (route.request().method() !== 'PUT') return route.continue();
    const response = await route.fetch({ postData: file.buffer });
    committed.resolve((await response.json()).route);
    await release.promise;
    await route.fulfill({ response });
  });
  await page.getByRole('button', { name: 'Share', exact: true }).click();
  const path = '/api/receive' + await committed.promise;
  expect((await page.request.get(path)).status()).toBe(200);
  const lostRace = page.waitForResponse(r => r.request().method() === 'DELETE');
  await page.getByRole('button', { name: 'Cancel upload' }).click();
  expect((await lostRace).status()).toBe(404);
  release.resolve();
  await expect(page.getByText(/Upload canceled/)).toBeVisible();
  await expect(page.getByText('Link ready')).toHaveCount(0);
  expect((await page.request.get(path)).status()).toBe(404);
});

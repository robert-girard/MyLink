import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

interface StoryEntry {
  id: string;
  title: string;
  name: string;
  type: 'story' | 'docs';
}

const indexPath = new URL('../../storybook-static/index.json', import.meta.url);
const index = JSON.parse(readFileSync(indexPath, 'utf8')) as {
  entries: Record<string, StoryEntry>;
};
const stories = Object.values(index.entries).filter(
  (entry) => entry.type === 'story' && !entry.title.startsWith('Example/'),
);

if (stories.length === 0) {
  test.skip('Waiting for production MyLink stories', () => {});
}

for (const story of stories) {
  test(`${story.title} / ${story.name}`, async ({ page }) => {
    const pageErrors: string[] = [];
    page.on('pageerror', (error) => pageErrors.push(error.message));

    const query = new URLSearchParams({ id: story.id, viewMode: 'story' });
    const response = await page.goto(`/iframe.html?${query}`);
    expect(response?.ok()).toBe(true);

    // The preview lifecycle marks completion after the story's play function.
    await expect(page.locator('html')).toHaveAttribute('data-story-ready', story.id, {
      timeout: 15_000,
    });
    await expect(page.locator('body')).toHaveClass(/sb-show-main/);
    await page.evaluate(() => document.fonts.ready);
    expect(pageErrors).toEqual([]);

    await expect(page).toHaveScreenshot(`${story.id}.png`, { fullPage: true });
    expect(pageErrors).toEqual([]);
  });
}

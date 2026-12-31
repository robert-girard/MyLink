import { readdirSync, readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

interface StoryEntry {
  id: string;
  title: string;
  name: string;
  importPath: string;
  type: 'story' | 'docs';
}

const indexPath = new URL('../../storybook-static/index.json', import.meta.url);
const index = JSON.parse(readFileSync(indexPath, 'utf8')) as {
  entries: Record<string, StoryEntry>;
};
const stories = Object.values(index.entries).filter(
  (entry) => entry.type === 'story' && entry.importPath.startsWith('./src/components/') &&
    !entry.title.startsWith('Example/'),
);

if (stories.length === 0) {
  throw new Error('The Storybook index contains no production MyLink stories');
}
const components = new URL('../../src/components/', import.meta.url);
for (const file of readdirSync(components).filter(name => name.endsWith('.stories.tsx'))) {
  if (!stories.some(story => story.importPath === './src/components/' + file)) {
    throw new Error(`Missing production stories from ${file} in the screenshot suite`);
  }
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

    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    for (const control of await page.locator('button, input:not([type=hidden]), select').all()) {
      if (!await control.isVisible()) continue;
      const target = await control.evaluate(element => {
        const label = element.closest('label');
        const { width, height } = (label ?? element).getBoundingClientRect();
        return Math.min(width, height);
      });
      expect(target).toBeGreaterThanOrEqual(44);
    }

    await expect(page).toHaveScreenshot(`${story.id}.png`, { fullPage: true });
    if (story.id === 'components-button--variants') {
      // Native pointer and keyboard states cannot be held by synthetic story events.
      const buttons = page.getByRole('button');
      for (const button of await buttons.all()) {
        const variant = await button.innerText();
        const prefix = `${story.id}-${variant.toLowerCase().replaceAll(' ', '-')}`;
        await button.focus();
        await page.keyboard.press('Shift');
        await expect(button).toBeFocused();
        await expect(page).toHaveScreenshot(`${prefix}-focus.png`, { fullPage: true });
        await button.blur();
        await button.hover();
        await expect(page).toHaveScreenshot(`${prefix}-hover.png`, { fullPage: true });
        await page.mouse.down();
        await expect(page).toHaveScreenshot(`${prefix}-pressed.png`, { fullPage: true });
        await page.mouse.up();
        await page.mouse.move(0, 0);
      }
    }
    expect(pageErrors).toEqual([]);
  });
}

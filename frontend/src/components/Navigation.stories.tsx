import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Navigation } from './Navigation';

const meta = preview.meta({
  component: Navigation,
  parameters: { layout: 'fullscreen' },
  args: { role: 'admin', current: 'Accounts', onSignOut: fn() },
});

export const Public = meta.story({
  args: { role: undefined },
  play: async ({ canvas }) => {
    await expect(canvas.queryByRole('navigation')).not.toBeInTheDocument();
  },
});

export const Administrator = meta.story({});
export const Sender = meta.story({
  args: { role: 'sender', current: 'Share' },
  play: async ({ canvas, userEvent, args }) => {
    const menu = canvas.queryByRole('button', { name: 'Menu' });
    if (menu) await userEvent.click(menu);
    await expect(canvas.getByRole('link', { name: 'Share' })).toHaveAttribute('aria-current', 'page');
    await expect(canvas.getByRole('link', { name: 'My shares' })).toHaveAttribute('href', '#my-shares');
    await expect(canvas.queryByRole('link', { name: 'Accounts' })).not.toBeInTheDocument();
    await userEvent.click(canvas.getByRole('button', { name: 'Sign out' }));
    await expect(args.onSignOut).toHaveBeenCalledTimes(1);
  },
});

export const Expanded = meta.story({
  play: async ({ canvas, userEvent }) => {
    const menu = canvas.queryByRole('button', { name: 'Menu' });
    if (menu) {
      menu.focus();
      await userEvent.keyboard('{Enter}');
      await expect(menu).toHaveAttribute('aria-expanded', 'true');
      await userEvent.tab();
      await userEvent.keyboard('{Escape}');
      await expect(menu).toHaveFocus();
      await expect(menu).toHaveAttribute('aria-expanded', 'false');
      await userEvent.keyboard('{Enter}');
    }
    for (const name of ['All shares', 'Settings', 'Event history']) {
      await expect(canvas.getByRole('link', { name })).toBeVisible();
    }
    const current = canvas.getByRole('link', { name: 'Accounts' });
    await expect(current).toHaveAttribute('aria-current', 'page');
    current.focus();
  },
});

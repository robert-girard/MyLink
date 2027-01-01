import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { ShareLink } from './ShareLink';

const meta = preview.meta({
  component: ShareLink,
  args: { url: 'https://transfer.northshore.example.org/river-lantern-sunflower-woodland-moon',
    expiresAt: Date.UTC(2027, 0, 2, 12), copy: fn(async () => {}) },
});
export const Ready = meta.story({});
export const Copied = meta.story({
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Copy link' }));
    await expect(args.copy).toHaveBeenCalledExactlyOnceWith(args.url);
    await expect(canvas.getByRole('status')).toHaveTextContent('Link copied');
  },
});
export const CopyFailed = meta.story({
  args: { copy: fn(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button'));
    await expect(canvas.getByText(args.url)).toBeVisible();
    await expect(canvas.getByRole('status')).toHaveTextContent('manually');
  },
});
export const Dismissed = meta.story({
  args: { share: fn(async () => { throw new DOMException('', 'AbortError'); }) },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Share link' }));
    await expect(args.share).toHaveBeenCalledExactlyOnceWith({ url: args.url });
    await expect(canvas.getByRole('button', { name: 'Copy link' })).toBeEnabled();
  },
});
export const ShareFailed = meta.story({
  args: { share: fn(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Share link' }));
    await expect(canvas.getByRole('status')).toHaveTextContent('Sharing failed');
    await expect(canvas.getByRole('button', { name: 'Copy link' })).toBeEnabled();
  },
});

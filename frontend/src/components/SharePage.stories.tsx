import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Navigation } from './Navigation';
import { SharePage, type Upload } from './SharePage';
import '../style.css';

const result = {
  id: '3ef90a2c91d8e8c931798dee46a7b44ce2cf04b2e565304cde61aec818951b44',
  url: 'https://transfer.example.org/river-lamp-birch-field-star',
  expiresAt: Date.UTC(2027, 0, 2, 12),
};
const file = new File(['file'], 'Inspection report.pdf');
const uploading: Upload = (_, progress, signal) => new Promise((_, reject) => {
  progress({ sent: 2, remaining: 'About 6 seconds remaining' });
  signal.addEventListener('abort', () => reject(signal.reason));
});

const meta = preview.meta({
  component: SharePage,
  parameters: { layout: 'fullscreen' },
  decorators: [Story => <>
    <Navigation role="sender" current="Share" />
    <main id="main" className="app-shell"><h1>Share</h1><Story /></main>
  </>],
  args: {
    limits: { file_bytes: 2_500_000_000, lifetime_seconds: 86400 },
    onUpload: fn<Upload>(async () => result),
    copy: fn(async () => {}),
  },
});

export const Empty = meta.story({});
export const Selected = meta.story({
  play: async ({ canvas, userEvent, canvasElement, args }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await expect(canvas.getByLabelText('Link lifetime')).toHaveValue('86400');
    await expect(args.onUpload).not.toHaveBeenCalled();
  },
});
export const Invalid = meta.story({
  play: async ({ canvas, userEvent, canvasElement, args }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.click(canvas.getByLabelText(/Private reference/));
    await userEvent.paste('x'.repeat(101));
    await userEvent.type(canvas.getByLabelText(/^Password/), 'private');
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), 'wrong');
    await expect(canvas.getByText('Passwords must match.')).toBeVisible();
    await expect(canvas.getByText('Use at most 100 characters.')).toBeVisible();
    await expect(canvas.getByRole('button', { name: 'Share' })).toBeDisabled();
    await expect(args.onUpload).not.toHaveBeenCalled();
    canvas.getByLabelText(/^Confirm password/).blur();
  },
});
export const Uploading = meta.story({
  args: { onUpload: fn(uploading) },
  play: async ({ canvas, userEvent, canvasElement, args }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.click(canvas.getByRole('button', { name: 'Share' }));
    await expect(canvas.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '50');
    await expect(args.onUpload).toHaveBeenCalledTimes(1);
  },
});
export const Canceled = meta.story({
  args: { onUpload: fn(uploading) },
  play: async ({ canvas, userEvent, canvasElement }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.click(canvas.getByRole('button', { name: 'Share' }));
    await userEvent.click(canvas.getByRole('button', { name: 'Cancel upload' }));
    await expect(await canvas.findByText(/Upload canceled/)).toBeVisible();
    await expect(canvas.queryByText(result.url)).toBeNull();
  },
});
export const Limit = meta.story({
  args: { onUpload: fn<Upload>(async () => ({ error: 'You have reached your limit of 3 active shares.' })) },
  play: async ({ canvas, userEvent, canvasElement }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.click(canvas.getByRole('button', { name: 'Share' }));
    await expect(await canvas.findByText(/3 active shares/)).toBeVisible();
    await expect(canvas.getByRole('button', { name: 'Share' })).toBeEnabled();
  },
});
export const Published = meta.story({
  play: async ({ canvas, userEvent, canvasElement, args }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.selectOptions(canvas.getByLabelText('Link lifetime'), '900');
    await userEvent.type(canvas.getByLabelText(/Private reference/), 'North');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'sample');
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), 'sample');
    await userEvent.click(canvas.getByRole('button', { name: 'Share' }));
    await expect(args.onUpload).toHaveBeenCalledExactlyOnceWith(
      { file, reference: 'North', password: 'sample', lifetime_seconds: 900 },
      expect.any(Function), expect.any(AbortSignal));
    await expect(await canvas.findByText(result.id)).toBeVisible();
    await userEvent.click(canvas.getByRole('button', { name: 'Copy link' }));
    await expect(args.copy).toHaveBeenCalledExactlyOnceWith(result.url);
  },
});
export const Interrupted = meta.story({
  args: { onUpload: fn<Upload>(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent, canvasElement }) => {
    await userEvent.upload(canvasElement.querySelector('input[type=file]')!, file);
    await userEvent.click(canvas.getByRole('button', { name: 'Share' }));
    await expect(await canvas.findByText(/Upload interrupted/)).toBeVisible();
    await expect(canvas.queryByText(result.url)).toBeNull();
  },
});

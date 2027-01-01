import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { DownloadPanel } from './DownloadPanel';
import { archive } from './handoffFixtures';

const meta = preview.meta({
  component: (props: { state: Parameters<typeof DownloadPanel>[0]['state']; file: typeof archive; onDownload: () => void }) =>
    <DownloadPanel {...props} />,
  args: { state: 'ready', file: archive, onDownload: fn() },
});
export const Ready = meta.story({
  play: async ({ args, userEvent, canvas }) => {
    await expect(args.onDownload).not.toHaveBeenCalled();
    await userEvent.click(canvas.getByRole('button', { name: 'Download' }));
    await expect(args.onDownload).toHaveBeenCalledTimes(1);
  },
});
export const Pending = meta.story({ args: { state: 'pending' } });
export const Active = meta.story({
  args: { state: 'active' },
  play: async ({ canvas }) => { await expect(canvas.getByRole('button')).toBeDisabled(); },
});
export const Sent = meta.story({ args: { state: 'sent' } });
export const Protected = meta.story({
  args: { state: 'protected' },
  play: async ({ canvas }) => {
    await expect(canvas.queryByText(archive.name)).toBeNull();
    await expect(canvas.queryByRole('button')).toBeNull();
  },
});
export const Unavailable = meta.story({
  args: { state: 'unavailable' },
  play: async ({ canvas }) => {
    await expect(canvas.queryByText(archive.name)).toBeNull();
    await expect(canvas.queryByRole('button')).toBeNull();
  },
});

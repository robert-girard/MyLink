import { useState } from 'react';
import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { UploadProgress } from './UploadProgress';
import { archive, report } from './handoffFixtures';

const meta = preview.meta({
  component: UploadProgress,
  args: { file: report, state: 'uploading', onCancel: fn() },
});
export const Starting = meta.story({});
export const Uploading = meta.story({
  args: { file: archive, sent: 1_250_000_001, remaining: 'About 3 minutes remaining' },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '50');
    await expect(canvas.queryByText('Link ready')).toBeNull();
  },
});
export const Publishing = meta.story({ args: { sent: report.size, remaining: 'Preparing link…' } });
export const Canceling = meta.story({
  render: function Transfer(args) {
    const [busy, setBusy] = useState(false);
    return <UploadProgress {...args} state={busy ? 'canceling' : 'uploading'} sent={6_000_000}
      onCancel={() => { setBusy(true); args.onCancel(); }} />;
  },
  play: async ({ userEvent, canvas, args }) => {
    const cancel = canvas.getByRole('button', { name: 'Cancel upload' });
    await userEvent.click(cancel);
    await expect(args.onCancel).toHaveBeenCalledTimes(1);
    await expect(cancel).toBeDisabled();
  },
});
export const Interrupted = meta.story({
  args: { state: 'interrupted', onRetry: fn() },
  play: async ({ userEvent, canvas, args }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Try again' }));
    await expect(args.onRetry).toHaveBeenCalledTimes(1);
  },
});
export const Canceled = meta.story({ args: { state: 'canceled' } });
export const Complete = meta.story({ args: { state: 'complete' } });

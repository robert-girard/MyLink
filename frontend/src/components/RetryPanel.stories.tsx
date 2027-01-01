import { useState } from 'react';
import { expect, fn, mocked } from 'storybook/test';
import preview from '../../.storybook/preview';
import { RetryPanel } from './RetryPanel';

const meta = preview.meta({
  component: RetryPanel,
  args: { state: 'available', outcome: 'sent', remaining: 3, deadline: 60_000, now: () => 0, onRetry: fn() },
});
export const Sent = meta.story({});
export const Interrupted = meta.story({ args: { outcome: 'interrupted', deadline: 600_000 } });
export const CustomWindow = meta.story({ args: { outcome: 'interrupted', deadline: 7200_000 } });
export const FinalSecond = meta.story({ args: { remaining: 1, deadline: 1000 } });
export const Pending = meta.story({
  args: { state: 'pending' },
  play: async ({ canvas }) => { await expect(canvas.getByRole('button')).toBeDisabled(); },
});
export const Rejected = meta.story({
  args: { state: 'rejected' },
  play: async ({ canvas }) => { await expect(canvas.getByText('3 retries remaining')).toBeVisible(); },
});
export const Accepted = meta.story({
  render: function Attempt(args) {
    const [active, setActive] = useState(false);
    return <RetryPanel {...args} state={active ? 'active' : 'available'} remaining={active ? 2 : 3}
      onRetry={() => { args.onRetry(); setActive(true); }} />;
  },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button'));
    await expect(args.onRetry).toHaveBeenCalledTimes(1);
    await expect(canvas.queryByRole('button')).toBeNull();
    await expect(canvas.getByRole('status')).toHaveTextContent('2 retries remaining');
  },
});
export const Expired = meta.story({
  args: { now: fn(() => 0) },
  play: async ({ canvas, userEvent, args }) => {
    const retry = canvas.getByRole('button');
    mocked(args.now!).mockReturnValue(args.deadline);
    await userEvent.click(retry);
    await expect(args.onRetry).not.toHaveBeenCalled();
    await expect(canvas.queryByRole('button')).toBeNull();
  },
});
export const Exhausted = meta.story({ args: { remaining: 0 } });
export const Canceled = meta.story({ args: { state: 'canceled' } });
export const Unauthorized = meta.story({ args: { state: 'unavailable' } });

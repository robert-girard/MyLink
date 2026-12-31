import { useState } from 'react';
import { expect, fn, waitFor } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button } from './Button';
import { Countdown } from './Countdown';

const meta = preview.meta({
  component: Countdown,
  args: { deadline: 165_000, now: () => 0, onExpire: fn() },
});

export const RetryWindow = meta.story({});
export const Hours = meta.story({
  args: { deadline: 3_723_000 },
  play: async ({ canvas }) => {
    const timer = canvas.getByRole('timer', { name: '1 hour 2 minutes 3 seconds' });
    await expect(timer).toHaveTextContent('01:02:03');
    await expect(timer).toHaveAttribute('aria-live', 'off');
  },
});
export const NearDeadline = meta.story({ args: { deadline: 1_000 } });
export const Expired = meta.story({
  args: { deadline: 0 },
  play: async ({ canvas, args }) => {
    await expect(canvas.getByRole('timer', { name: '0 seconds' })).toHaveTextContent('00:00');
    await expect(args.onExpire).toHaveBeenCalledTimes(1);
  },
});

export const ReplacedDeadline = meta.story({
  render: function Clock(args) {
    const [time, setTime] = useState(0);
    const [deadline, setDeadline] = useState(2000);
    return <>
      <Countdown {...args} deadline={deadline} now={() => time} />
      <div className="story-actions">
        <Button onClick={() => setTime(time + 1000)}>Advance one second</Button>
        <Button variant="secondary" onClick={() => setDeadline(time + 60000)}>New deadline</Button>
      </div>
    </>;
  },
  play: async ({ canvas, userEvent, args }) => {
    const timer = canvas.getByRole('timer');
    await expect(timer).toHaveTextContent('00:02');
    for (const value of ['00:01', '00:00', '00:00']) {
      await userEvent.click(canvas.getByRole('button', { name: 'Advance one second' }));
      await waitFor(() => expect(timer).toHaveTextContent(value));
    }
    await expect(args.onExpire).toHaveBeenCalledTimes(1);
    await userEvent.click(canvas.getByRole('button', { name: 'New deadline' }));
    await waitFor(() => expect(timer).toHaveTextContent('01:00'));
    await expect(timer).toHaveAccessibleName('1 minute');
  },
});

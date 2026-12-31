import { useState } from 'react';
import { expect, fn, waitFor } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button } from './Button';
import { PasswordDelay } from './PasswordDelay';

const meta = preview.meta({
  component: PasswordDelay,
  args: { deadline: 4000, now: () => 0, onExpire: fn() },
});
export const FourSeconds = meta.story({});
export const OneHour = meta.story({
  args: { deadline: 3600000 },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole('timer')).toHaveTextContent('01:00:00');
  },
});
export const Ready = meta.story({
  render: function Clock(args) {
    const [time, setTime] = useState(0);
    return <>
      <PasswordDelay {...args} now={() => time} />
      <Button onClick={() => setTime(time + 1000)}>Advance one second</Button>
    </>;
  },
  play: async ({ canvas, userEvent, args }) => {
    for (const seconds of [4, 3, 2, 1, 0]) {
      await waitFor(() => expect(canvas.getByRole('timer')).toHaveTextContent('00:0' + seconds));
      await userEvent.click(canvas.getByRole('button'));
    }
    await expect(canvas.getByRole('status')).toHaveTextContent('You can try again now.');
    await expect(args.onExpire).toHaveBeenCalledTimes(1);
  },
});

import { useState } from 'react';
import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button } from './Button';
import { ProgressBar } from './ProgressBar';

const meta = preview.meta({ component: ProgressBar, args: { label: 'Upload progress' } });

export const Starting = meta.story({ args: { percent: 0 } });
export const Uploading = meta.story({ args: { percent: 64 } });
export const Indeterminate = meta.story({
  play: async ({ canvas }) => {
    const bar = canvas.getByRole('progressbar', { name: 'Upload progress' });
    await expect(bar).not.toHaveAttribute('aria-valuenow');
    await expect(canvas.queryByText(/%/)).not.toBeInTheDocument();
  },
});
export const Complete = meta.story({
  render: function Transfer(args) {
    const [percent, setPercent] = useState(0);
    return <>
      <ProgressBar {...args} percent={percent} />
      <Button disabled={percent === 100} onClick={() => setPercent(percent + 50)}>Send next part</Button>
    </>;
  },
  play: async ({ canvas, userEvent }) => {
    const bar = canvas.getByRole('progressbar');
    const start = bar.getBoundingClientRect();
    for (const value of [0, 50, 100]) {
      if (value) await userEvent.click(canvas.getByRole('button'));
      await expect(bar).toHaveAttribute('aria-valuenow', String(value));
      await expect(canvas.getByText(`${value}%`)).toBeVisible();
      await expect(bar.getBoundingClientRect().top).toBe(start.top);
      const width = bar.firstElementChild!.getBoundingClientRect().width;
      await expect(width).toBeCloseTo(bar.getBoundingClientRect().width * value / 100, 1);
    }
  },
});

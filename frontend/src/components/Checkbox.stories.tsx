import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Checkbox } from './Checkbox';

const meta = preview.meta({
  component: Checkbox,
  args: { label: 'Give administrator permissions', onChange: fn() },
});

export const Unchecked = meta.story({});
export const Checked = meta.story({
  args: { defaultChecked: true },
  play: async ({ canvas, args, userEvent }) => {
    const input = canvas.getByRole('checkbox');
    await expect(input).toBeChecked();
    await userEvent.click(input);
    await expect(input).not.toBeChecked();
    await expect(args.onChange).toHaveBeenCalledTimes(1);
    await userEvent.click(canvas.getByText(args.label));
    await expect(input).toBeChecked();
    await expect(args.onChange).toHaveBeenCalledTimes(2);
  },
});
export const Keyboard = meta.story({
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.tab();
    await userEvent.keyboard(' ');
    const input = canvas.getByRole('checkbox');
    await expect(input).toHaveFocus();
    await expect(input).toBeChecked();
    await expect(args.onChange).toHaveBeenCalledTimes(1);
  },
});
export const Disabled = meta.story({
  args: { disabled: true, defaultChecked: true, hint: 'Only root can remove administrator permissions.' },
  play: async ({ canvas, args }) => {
    await expect(canvas.getByRole('checkbox')).toBeDisabled();
    await expect(args.onChange).not.toHaveBeenCalled();
  },
});
export const LongLabel = meta.story({
  args: { label: 'Keep event history without a time limit after the shared file has been deleted' },
});

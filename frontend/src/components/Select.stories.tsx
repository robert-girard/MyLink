import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Select } from './Select';

const meta = preview.meta({
  component: Select,
  args: {
    label: 'Link lifetime', hint: 'Time starts when the link is ready.', defaultValue: '24',
    children: <>
      <option value="1">1 hour</option>
      <option value="24">24 hours</option>
    </>,
    onChange: fn(),
  },
});

export const Default = meta.story({});
export const Selected = meta.story({
  play: async ({ canvas, userEvent, args }) => {
    const input = canvas.getByRole('combobox', { name: args.label });
    await expect(input).toHaveAccessibleDescription(args.hint);
    await expect(input).toHaveValue('24');
    await userEvent.selectOptions(input, '1');
    await expect(input).toHaveValue('1');
    await expect(args.onChange).toHaveBeenCalledTimes(1);
  },
});
export const Focused = meta.story({
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByRole('combobox')).toHaveFocus();
  },
});
export const LongOption = meta.story({
  args: { children: <option value="24">24 hours (maximum lifetime)</option> },
});
export const Invalid = meta.story({
  args: { error: 'Choose a shorter lifetime.' },
  play: async ({ canvas }) => { await expect(canvas.getByRole('combobox')).toBeInvalid(); },
});
export const Disabled = meta.story({
  args: { disabled: true },
  play: async ({ canvas, args }) => {
    await expect(canvas.getByRole('combobox')).toBeDisabled();
    await expect(args.onChange).not.toHaveBeenCalled();
  },
});

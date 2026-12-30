import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { TextInput } from './TextInput';

const meta = preview.meta({
  component: TextInput,
  args: { label: 'Account name', autoComplete: 'username' },
});

export const Empty = meta.story({});
export const Filled = meta.story({
  play: async ({ canvas, userEvent }) => {
    const input = canvas.getByRole('textbox');
    await userEvent.type(input, 'sam');
    await userEvent.paste('-lee');
    await expect(input).toHaveValue('sam-lee');
    input.blur();
  },
});
export const Focused = meta.story({
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByLabelText('Account name')).toHaveFocus();
  },
});
export const Invalid = meta.story({
  args: { error: 'Enter an account name.', required: true },
});
export const ReadOnly = meta.story({
  args: { readOnly: true, defaultValue: 'sam' },
  play: async ({ canvas, userEvent }) => {
    const input = canvas.getByRole('textbox');
    await userEvent.type(input, 'lee');
    await expect(input).toHaveValue('sam');
  },
});
export const Disabled = meta.story({
  args: { disabled: true, defaultValue: 'sam' },
  play: async ({ canvas }) => {
    const input = canvas.getByRole('textbox');
    await expect(input).toBeDisabled();
    await expect(input).toHaveValue('sam');
  },
});
export const FileSize = meta.story({
  args: {
    label: 'Maximum file size (GB)', hint: 'Use increments of 0.1 GB.',
    autoComplete: 'off', type: 'number', min: 0.1, step: 0.1, defaultValue: '3.0',
  },
  play: async ({ canvas, userEvent }) => {
    const input = canvas.getByRole('spinbutton');
    await userEvent.clear(input);
    await expect(input).toHaveValue(null);
    await userEvent.type(input, '0');
    await expect(input).toHaveValue(0);
    await expect(input).toBeInvalid();
    await userEvent.clear(input);
    await userEvent.type(input, '2.5');
    await expect(input).toHaveValue(2.5);
    await expect(input).toBeValid();
  },
});

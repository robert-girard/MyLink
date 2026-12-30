import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { PasswordInput } from './PasswordInput';

const meta = preview.meta({
  component: PasswordInput,
  args: { label: 'Password', autoComplete: 'current-password' },
});

export const Masked = meta.story({
  args: { defaultValue: 'example only' },
  play: async ({ canvas }) => {
    const input = canvas.getByLabelText('Password');
    await expect(input).toHaveAttribute('type', 'password');
    await expect(input).toHaveAttribute('autocomplete', 'current-password');
  },
});
export const Revealed = meta.story({
  play: async ({ canvas, userEvent }) => {
    const input = canvas.getByLabelText<HTMLInputElement>('Password');
    await userEvent.type(input, 'sample');
    await userEvent.paste(' only');
    input.setSelectionRange(2, 4);
    await userEvent.click(canvas.getByRole('button', { name: /Show Password/ }));
    await expect(input).toHaveAttribute('type', 'text');
    await expect(input).toHaveValue('sample only');
    await expect(input).toHaveFocus();
    await expect(input.selectionStart).toBe(2);
    await expect(input.selectionEnd).toBe(4);
    await expect(canvas.getByRole('button', { name: /Hide Password/ })).toBeVisible();
  },
});
export const Keyboard = meta.story({
  args: { defaultValue: 'sample only', autoComplete: 'new-password' },
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await userEvent.tab();
    const toggle = canvas.getByRole('button');
    await expect(toggle).toHaveFocus();
    await userEvent.keyboard('{Enter}');
    await expect(toggle).toHaveAccessibleName('Hide Password');
    await userEvent.keyboard(' ');
    await expect(toggle).toHaveFocus();
    await expect(canvas.getByLabelText('Password')).toHaveValue('sample only');
    await expect(canvas.getByLabelText('Password')).toHaveAttribute('type', 'password');
  },
});
export const Invalid = meta.story({
  args: {
    label: 'Confirm password', autoComplete: 'new-password',
    error: 'Passwords must match.', defaultValue: 'example',
  },
});
export const Disabled = meta.story({
  args: { disabled: true, hint: 'Try again in 4 seconds.' },
  play: async ({ canvas }) => {
    await expect(canvas.getByLabelText('Password')).toBeDisabled();
    await expect(canvas.getByRole('button')).toBeDisabled();
  },
});

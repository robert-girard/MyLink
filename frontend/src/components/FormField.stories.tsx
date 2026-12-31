import { useState } from 'react';
import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { FormField } from './FormField';

const meta = preview.meta({
  component: FormField,
  args: {
    label: 'Account name',
    hint: 'Use the name provided by your administrator.',
    children: props => <input {...props} />,
  },
});

export const Labels = meta.story({
  render: args => (
    <>
      <FormField {...args} required />
      <FormField label="Share password (optional)">
        {props => <input {...props} type="password" autoComplete="new-password" />}
      </FormField>
    </>
  ),
  play: async ({ canvas, userEvent }) => {
    const name = canvas.getByRole('textbox', { name: 'Account name (required)' });
    const password = canvas.getByLabelText('Share password (optional)');
    await expect(name.id).not.toBe(password.id);
    await userEvent.click(canvas.getByText('Account name (required)'));
    await expect(name).toHaveFocus();
    await expect(name).toBeRequired();
    await userEvent.click(canvas.getByText('Share password (optional)'));
    await expect(password).toHaveFocus();
  },
});

export const Invalid = meta.story({
  args: { error: 'Enter your account name.\nIf you do not have an account, contact your administrator.' },
  play: async ({ canvas, args }) => {
    const input = canvas.getByRole('textbox');
    await expect(input).toBeInvalid();
    await expect(input).toHaveAccessibleDescription(`${args.hint} ${args.error}`);
  },
});

export const Corrected = meta.story({
  render: function Correction({ hint, label }) {
    const [value, setValue] = useState('');
    return (
      <FormField label={label} hint={hint} error={value ? undefined : 'Enter your account name.'}>
        {props => <input {...props} value={value} onChange={event => setValue(event.target.value)} />}
      </FormField>
    );
  },
  play: async ({ canvas, userEvent, args }) => {
    const input = canvas.getByRole('textbox');
    await expect(input).toBeInvalid();
    await userEvent.type(input, 'sam');
    await expect(input).toBeValid();
    await expect(input).toHaveAccessibleDescription(args.hint);
    await expect(canvas.queryByText('Enter your account name.')).not.toBeInTheDocument();
  },
});

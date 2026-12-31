import { useState } from 'react';
import { expect, fn, waitFor } from 'storybook/test';
import preview from '../../.storybook/preview';
import { ChangePasswordForm } from './ChangePasswordForm';

const meta = preview.meta({
  component: ChangePasswordForm,
  args: { account: 'alex', onChangePassword: fn(async () => {}) },
});
const sample = 'example only password';
export const Initial = meta.story({});
export const Missing = meta.story({
  args: { account: 'long.account.name.for.a.sender.with.a.narrow.viewport' },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Change password' }));
    await waitFor(() => expect(canvas.getByLabelText(/^New password/)).toHaveFocus());
    await expect(args.onChangePassword).not.toHaveBeenCalled();
  },
});
export const Mismatch = meta.story({
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByLabelText(/^New password/), sample);
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), 'different{Enter}');
    await waitFor(() => expect(canvas.getByLabelText(/^Confirm password/)).toHaveFocus());
    await expect(canvas.getByText('Passwords must match.')).toBeVisible();
    await expect(args.onChangePassword).not.toHaveBeenCalled();
  },
});
export const Rejected = meta.story({
  args: { onChangePassword: fn(async () => 'Choose a password different from your temporary password.') },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByLabelText(/^New password/), sample);
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), sample + '{Enter}');
    await waitFor(() => expect(canvas.getByLabelText(/^New password/)).toHaveFocus());
    await expect(canvas.getByRole('button', { name: 'Change password' })).toBeEnabled();
    await expect(args.onChangePassword).toHaveBeenCalledTimes(1);
  },
});
export const ConnectionError = meta.story({
  args: { onChangePassword: fn(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent }) => {
    await userEvent.type(canvas.getByLabelText(/^New password/), sample);
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), sample + '{Enter}');
    await expect(canvas.getByRole('alert')).toBeVisible();
  },
});
export const Pending = meta.story({
  args: { onChangePassword: fn(() => new Promise<void>(() => {})) },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByLabelText(/^New password/), sample);
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), sample + '{Enter}{Enter}');
    await expect(canvas.getByRole('button', { name: 'Change password' })).toBeDisabled();
    await expect(args.onChangePassword).toHaveBeenCalledTimes(1);
  },
});
export const Complete = meta.story({
  render: function Replace(args) {
    const [done, setDone] = useState(false);
    return done ? <p role="status">Password changed. You’re signed in.</p>
      : <ChangePasswordForm {...args} onChangePassword={async password => {
        await args.onChangePassword(password);
        setDone(true);
      }} />;
  },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByLabelText(/^New password/), sample);
    await userEvent.type(canvas.getByLabelText(/^Confirm password/), sample + '{Enter}');
    await expect(args.onChangePassword).toHaveBeenCalledWith(sample);
    await expect(canvas.getByRole('status')).toHaveTextContent('Password changed.');
  },
});

import { useState } from 'react';
import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { ChangePasswordForm } from './ChangePasswordForm';
import { LoginForm } from './LoginForm';
import { Navigation } from './Navigation';

const meta = preview.meta({
  component: LoginForm,
  args: { now: () => 0, onLogin: fn(async () => {}) },
});

export const Empty = meta.story({});
export const KeyboardFocus = meta.story({
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByRole('textbox')).toHaveFocus();
  },
});
export const Delayed = meta.story({
  args: { onLogin: fn(async (name: string) => ({ name, deadline: 4000 })) },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByRole('textbox'), 'alex');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(canvas.getByRole('timer')).toHaveTextContent('00:04');
    await expect(canvas.getByRole('button', { name: 'Sign in' })).toBeDisabled();
    await userEvent.keyboard('{Enter}');
    await expect(args.onLogin).toHaveBeenCalledTimes(1);
    await expect(args.onLogin).toHaveBeenCalledWith('alex', 'example');
  },
});
export const Restored = meta.story({
  args: { initialDelay: { name: 'alex', deadline: 2000 } },
  play: async ({ canvas, userEvent }) => {
    const button = canvas.getByRole('button', { name: 'Sign in' });
    await expect(button).toBeDisabled();
    await userEvent.type(canvas.getByRole('textbox'), 'a');
    await expect(button).toBeEnabled();
    await userEvent.keyboard('{Backspace}');
    await expect(button).toBeDisabled();
  },
});
export const Pending = meta.story({
  args: { onLogin: fn(() => new Promise<void>(() => {})) },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByRole('textbox'), 'alex');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}{Enter}');
    await expect(canvas.getByRole('button', { name: 'Sign in' })).toBeDisabled();
    await expect(args.onLogin).toHaveBeenCalledTimes(1);
  },
});
export const ConnectionError = meta.story({
  args: { onLogin: fn(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent }) => {
    await userEvent.type(canvas.getByRole('textbox'), 'alex');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(canvas.getByRole('alert')).toBeVisible();
  },
});

export const Temporary = meta.story({
  render: function FirstLogin(args) {
    const [account, setAccount] = useState('');
    return account
      ? <ChangePasswordForm account={account} onChangePassword={async () => {}} />
      : <LoginForm {...args} onLogin={async (name, password) => {
        await args.onLogin(name, password);
        setAccount(name);
      }} />;
  },
  play: async ({ canvas, userEvent }) => {
    await userEvent.type(canvas.getByRole('textbox'), 'alex');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(canvas.getByLabelText(/^New password/)).toBeVisible();
    await expect(canvas.queryByRole('navigation')).not.toBeInTheDocument();
  },
});

export const SignedIn = meta.story({
  render: function Login(args) {
    const [signedIn, setSignedIn] = useState(false);
    return signedIn ? <Navigation role="sender" current="Share" onSignOut={() => setSignedIn(false)} />
      : <LoginForm {...args} onLogin={async (name, password) => {
        await args.onLogin(name, password);
        setSignedIn(true);
      }} />;
  },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByRole('textbox'), 'alex');
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(args.onLogin).toHaveBeenCalledTimes(1);
    await expect(canvas.getByText('MyLink')).toBeVisible();
  },
});

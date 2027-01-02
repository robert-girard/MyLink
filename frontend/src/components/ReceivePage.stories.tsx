import { useState } from 'react';
import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Navigation } from './Navigation';
import { ReceivePage, type Recipient } from './ReceivePage';
import { report } from './handoffFixtures';
import '../style.css';

const meta = preview.meta({
  component: ReceivePage,
  parameters: { layout: 'fullscreen' },
  decorators: [Story => <>
    <Navigation />
    <main className="app-shell"><h1>Receive a file</h1><Story /></main>
  </>],
  args: {
    recipient: { state: 'protected' },
    onUnlock: fn(async () => {}),
    now: () => 0,
  },
});
export const Loading = meta.story({ args: { recipient: { state: 'loading' } } });
export const Protected = meta.story({
  play: async ({ canvas, args }) => {
    await expect(canvas.queryByText(report.name)).toBeNull();
    await expect(args.onUnlock).not.toHaveBeenCalled();
  },
});
export const Delayed = meta.story({
  args: { recipient: { state: 'protected', deadline: 4000 } },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole('timer')).toHaveTextContent('00:04');
    await expect(canvas.getByRole('button', { name: 'Unlock' })).toBeDisabled();
  },
});
export const UnlockFailed = meta.story({
  args: { onUnlock: fn(async () => { throw new Error(); }) },
  play: async ({ canvas, userEvent }) => {
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(await canvas.findByRole('alert')).toHaveTextContent('Could not check');
  },
});
export const Unlocked = meta.story({
  render: function Example(args) {
    const [recipient, setRecipient] = useState<Recipient>(args.recipient);
    return <ReceivePage {...args} recipient={recipient} onUnlock={async password => {
      await args.onUnlock(password);
      setRecipient({ state: 'ready', file: report });
    }} />;
  },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(args.onUnlock).toHaveBeenCalledExactlyOnceWith('example');
    await expect(await canvas.findByText(report.name)).toBeVisible();
    await expect(canvas.getByRole('button', { name: 'Download' })).toBeDisabled();
  },
});
export const Available = meta.story({
  args: { recipient: { state: 'ready', file: report }, onDownload: fn() },
  play: async ({ canvas, userEvent, args }) => {
    await expect(args.onDownload).not.toHaveBeenCalled();
    await userEvent.click(canvas.getByRole('button', { name: 'Download' }));
    await expect(args.onDownload).toHaveBeenCalledTimes(1);
  },
});
export const Active = meta.story({
  args: { recipient: { state: 'ready', file: report }, onDownload: fn() },
  render: function Example(args) {
    const [recipient, setRecipient] = useState<Recipient>(args.recipient);
    return <ReceivePage {...args} recipient={recipient} onDownload={() => {
      args.onDownload?.();
      setRecipient({ state: 'active', file: report });
    }} />;
  },
  play: async ({ userEvent, canvas }) => {
    await userEvent.click(canvas.getByRole('button'));
    await expect(canvas.getByText('Downloading')).toBeVisible();
    await expect(canvas.getByRole('button')).toBeDisabled();
  },
});
export const Sent = meta.story({ args: { recipient: { state: 'sent', file: report } } });
export const Retry = meta.story({
  args: { recipient: { state: 'retry', outcome: 'interrupted', deadline: 600000, remaining: 3 }, onRetry: fn() },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Retry' }));
    await expect(args.onRetry).toHaveBeenCalledTimes(1);
  },
});
export const Unavailable = meta.story({ args: { recipient: { state: 'unavailable' } } });
export const CheckingPassword = meta.story({
  args: { onUnlock: fn(() => new Promise<void>(() => {})) },
  play: async ({ canvas, userEvent }) => {
    await userEvent.type(canvas.getByLabelText(/^Password/), 'example{Enter}');
    await expect(canvas.getByRole('button', { name: 'Unlock' })).toBeDisabled();
    canvas.getByLabelText(/^Password/).blur();
  },
});

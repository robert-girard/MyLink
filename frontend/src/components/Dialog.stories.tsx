import { useRef, useState, type ComponentProps } from 'react';
import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button } from './Button';
import { Dialog } from './Dialog';

function ShareActions(props: ComponentProps<typeof Dialog>) {
  const [open, setOpen] = useState(props.open);
  const [removed, setRemoved] = useState(false);
  const heading = useRef<HTMLHeadingElement>(null);

  return <>
    <h2 ref={heading} tabIndex={-1}>My shares</h2>
    {removed ? <p role="status">Share canceled.</p> :
      <Button variant="destructive" onClick={() => setOpen(true)}>Cancel share</Button>}
    <Dialog
      {...props}
      fallbackFocus={heading}
      open={open}
      onDismiss={() => { props.onDismiss(); setOpen(false); }}
      onConfirm={() => {
        props.onConfirm();
        setRemoved(true);
        setOpen(false);
      }}
    />
  </>;
}

const meta = preview.meta({
  component: Dialog,
  args: {
    open: false, title: 'Cancel this share?', destructive: true,
    children: <p>Canceling the share for inspection-report.pdf will stop the active download and disable the link.</p>,
    dismissLabel: 'Keep sharing', confirmLabel: 'Cancel share', onDismiss: fn(), onConfirm: fn(),
  },
  render: args => <ShareActions {...args} />,
});

export const Confirmation = meta.story({
  play: async ({ canvas, userEvent }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Cancel share' }));
    await expect(canvas.getByRole('dialog', { name: 'Cancel this share?' })).toBeVisible();
    const safe = canvas.getByRole('button', { name: 'Keep sharing' });
    await expect(safe).toHaveFocus();
    await userEvent.tab({ shift: true });
    await expect(canvas.getByRole('dialog').querySelector('button:last-child')).toHaveFocus();
    await userEvent.tab();
    await expect(safe).toHaveFocus();
  },
});

export const Dismissed = meta.story({
  play: async ({ canvas, userEvent, args }) => {
    const trigger = canvas.getByRole('button', { name: 'Cancel share' });
    await userEvent.click(trigger);
    await userEvent.keyboard('{Escape}');
    await expect(trigger).toHaveFocus();
    await expect(args.onDismiss).toHaveBeenCalledTimes(1);
    await userEvent.click(trigger);
    await userEvent.click(canvas.getByRole('button', { name: 'Keep sharing' }));
    await expect(trigger).toHaveFocus();
    await expect(args.onConfirm).not.toHaveBeenCalled();
    await expect(canvas.queryByRole('dialog')).not.toBeInTheDocument();
  },
});

export const Confirmed = meta.story({
  play: async ({ canvas, args, userEvent }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Cancel share' }));
    await userEvent.tab();
    await userEvent.keyboard('{Enter}');
    await expect(args.onConfirm).toHaveBeenCalledTimes(1);
    await expect(canvas.getByRole('heading', { name: 'My shares' })).toHaveFocus();
    await expect(canvas.getByRole('status')).toHaveTextContent('Share canceled.');
  },
});

export const Pending = meta.story({
  args: { open: true, pendingMessage: 'Canceling share…' },
  play: async ({ canvas, userEvent, args }) => {
    await userEvent.keyboard('{Escape}{Enter}');
    await expect(canvas.getByRole('dialog')).toBeVisible();
    await expect(canvas.getByRole('button', { busy: true })).toBeDisabled();
    await expect(args.onDismiss).not.toHaveBeenCalled();
    await expect(args.onConfirm).not.toHaveBeenCalled();
  },
});

export const Failed = meta.story({
  args: { open: true, error: 'Could not cancel this share. Try again.' },
  play: async ({ canvas, args }) => {
    await expect(canvas.getByRole('alert')).toHaveTextContent(args.error!);
    await expect(canvas.getByRole('button', { name: 'Keep sharing' })).toBeEnabled();
    await expect(args.onConfirm).not.toHaveBeenCalled();
  },
});

export const LongContent = meta.story({
  args: {
    open: true, title: 'Remove this account?', dismissLabel: 'Keep account', confirmLabel: 'Remove account',
    children: <>
      <p>Removing sam-lee will stop current uploads and downloads. All active links for this account will stop working.</p>
      <p>These files will be deleted from the server.</p>
      <ul>{Array.from({ length: 9 }, (_, i) =>
        <li key={i}>buildinginspectionwithannexandfloorplans20261230-revision-{i + 1}.pdf</li>
      )}</ul>
    </>,
  },
  play: async ({ canvas, userEvent }) => {
    await document.fonts.ready;
    const dialog = canvas.getByRole('dialog');
    if (dialog.scrollHeight > dialog.clientHeight) {
      await expect(canvas.getByRole('heading', { name: 'Remove this account?' })).toHaveFocus();
      await expect(dialog.scrollTop).toBe(0);
      await userEvent.tab();
    }
    await expect(canvas.getByRole('button', { name: 'Keep account' })).toHaveFocus();
    await userEvent.tab();
    await expect(canvas.getByRole('button', { name: 'Remove account' })).toHaveFocus();
    await userEvent.tab();
    await expect(canvas.getByRole('button', { name: 'Keep account' })).toHaveFocus();
    dialog.scrollTop = dialog.scrollHeight;
  },
});

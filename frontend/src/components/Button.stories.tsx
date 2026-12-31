import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button, type ButtonProps } from './Button';

const meta = preview.meta({
  component: Button,
  args: { children: 'Share', onClick: fn() },
});

const variants = [
  ['primary', 'Share'], ['secondary', 'Select file'], ['tertiary', 'Show password'],
  ['destructive', 'Cancel share'], ['confirm', 'Remove account'],
] as const;

function Examples(props: ButtonProps) {
  return (
    <div className="story-actions">
      {variants.map(([variant, label]) =>
        <Button {...props} key={variant} variant={variant}>{label}</Button>
      )}
    </div>
  );
}

export const Variants = meta.story({
  render: args => <Examples {...args} />,
  play: async ({ canvas, userEvent, args }) => {
    const share = canvas.getByRole('button', { name: 'Share' });
    await userEvent.click(share);
    await expect(args.onClick).toHaveBeenCalledTimes(1);
    await userEvent.keyboard('{Enter}');
    await expect(args.onClick).toHaveBeenCalledTimes(2);
    await userEvent.keyboard(' ');
    await expect(args.onClick).toHaveBeenCalledTimes(3);
    share.blur();
  },
});

export const KeyboardFocus = meta.story({
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByRole('button')).toHaveFocus();
  },
});

export const Disabled = meta.story({
  args: { disabled: true },
  render: args => <Examples {...args} />,
  play: async ({ canvas, args }) => {
    for (const button of canvas.getAllByRole('button')) await expect(button).toBeDisabled();
    await expect(args.onClick).not.toHaveBeenCalled();
  },
});

export const Pending = meta.story({
  args: { pending: true },
  render: args => <><Examples {...args} /><p role="status">Saving changes…</p></>,
  play: async ({ canvas, args }) => {
    for (const [, name] of variants) {
      await expect(canvas.getByRole('button', { name, busy: true })).toBeDisabled();
    }
    await expect(args.onClick).not.toHaveBeenCalled();
  },
});

export const LongLabel = meta.story({
  args: { children: 'Cancel this share and stop the active download', variant: 'confirm' },
});

const onSubmit = fn();
export const FormActions = meta.story({
  render: () => (
    <form className="story-actions" onSubmit={event => { event.preventDefault(); onSubmit(); }}>
      <Button variant="secondary">Back</Button>
      <Button type="submit">Save changes</Button>
    </form>
  ),
  play: async ({ canvas, userEvent }) => {
    onSubmit.mockClear();
    await userEvent.click(canvas.getByRole('button', { name: 'Back' }));
    await expect(onSubmit).not.toHaveBeenCalled();
    await userEvent.click(canvas.getByRole('button', { name: 'Save changes' }));
    await expect(onSubmit).toHaveBeenCalledTimes(1);
  },
});

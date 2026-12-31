import { expect, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { EmptyState } from './EmptyState';

const meta = preview.meta({
  component: EmptyState,
  args: {
    heading: 'No active shares',
    description: 'Share a file to get started.',
    action: { label: 'Share a file', onClick: fn() },
  },
});

export const MyShares = meta.story({
  play: async ({ canvas, args, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByRole('button', { name: 'Share a file' })).toHaveFocus();
    await userEvent.keyboard('{Enter}');
    await expect(args.action?.onClick).toHaveBeenCalledTimes(1);
  },
});

export const Unavailable = meta.story({
  args: {
    heading: 'This link is unavailable',
    description: 'Ask the sender for a new link if you still need the file.',
    action: undefined,
  },
  play: async ({ canvas, args }) => {
    await expect(canvas.getByRole('region', { name: args.heading })).toHaveTextContent(args.description);
    await expect(canvas.queryByRole('button')).not.toBeInTheDocument();
  },
});

export const History = meta.story({
  args: {
    heading: 'No events to show',
    description: 'When a share expires or someone cancels it, the removal time and outcome will appear here.',
    action: undefined,
  },
});

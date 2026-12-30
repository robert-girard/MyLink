import { useState } from 'react';
import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { StatusBadge } from './StatusBadge';
import { Button } from './Button';

const meta = preview.meta({ component: StatusBadge, args: { tone: 'info', children: 'Available' } });

export const ShareStates = meta.story({
  render: () => <div className="story-actions">
    <StatusBadge tone="info">Available</StatusBadge>
    <StatusBadge tone="info">Uploading</StatusBadge>
    <StatusBadge tone="info">Downloading</StatusBadge>
    <StatusBadge tone="warning">Retry available</StatusBadge>
    <StatusBadge tone="success">File sent</StatusBadge>
    <StatusBadge tone="success">Link ready</StatusBadge>
    <StatusBadge tone="muted">Unavailable</StatusBadge>
    <StatusBadge tone="muted">Expired</StatusBadge>
    <StatusBadge tone="muted">Canceled</StatusBadge>
    <StatusBadge tone="error">Upload interrupted</StatusBadge>
  </div>,
});
export const LongLabel = meta.story({
  args: { tone: 'warning', children: 'Download interrupted. Retry available in this browser profile.' },
});
export const Changed = meta.story({
  render: function ChangingStatus() {
    const [ready, setReady] = useState(false);
    return <>
      {ready ? <StatusBadge tone="success">Link ready</StatusBadge> : <StatusBadge tone="info">Uploading</StatusBadge>}
      <Button disabled={ready} onClick={() => setReady(true)}>Finish upload</Button>
    </>;
  },
  play: async ({ canvas, userEvent }) => {
    await userEvent.click(canvas.getByRole('button'));
    await expect(canvas.getByText('Link ready')).toBeVisible();
    await expect(canvas.queryByText('Uploading')).not.toBeInTheDocument();
  },
});

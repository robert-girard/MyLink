import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { FileSummary } from './FileSummary';
import { archive, report } from './handoffFixtures';

const meta = preview.meta({ component: FileSummary, args: { file: report } });
export const Recipient = meta.story({
  play: async ({ canvas }) => {
    await expect(canvas.getByText(report.name)).toBeVisible();
    await expect(canvas.getByText('24 MB')).toBeVisible();
    await expect(canvas.queryByText(/estimate/)).toBeNull();
  },
});
export const Sender = meta.story({ args: { estimate: 'About 8 seconds to upload' } });
export const Precision = meta.story({
  render: () => <>
    <FileSummary file={{ ...archive, size: 2_500_000_000 }} estimate={null} />
    <FileSummary file={archive} estimate={null} />
  </>,
  play: async ({ canvas }) => {
    await expect(canvas.getAllByText('2.5 GB')).toHaveLength(2);
    await expect(canvas.getAllByText(archive.name)).toHaveLength(2);
    await expect(canvas.getAllByText('No estimate available')).toHaveLength(2);
  },
});

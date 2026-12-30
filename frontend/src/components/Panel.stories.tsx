import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Button } from './Button';
import { TextInput } from './TextInput';
import { Panel } from './Panel';

const meta = preview.meta({ component: Panel });

export const Account = meta.story({
  args: {
    children: <>
      <h2>Account details</h2>
      <form className="story-stack">
        <TextInput label="Account name" defaultValue="sam-lee" />
        <div className="story-actions">
          <Button variant="secondary">Back</Button>
          <Button>Save changes</Button>
        </div>
      </form>
    </>,
  },
  play: async ({ canvas, userEvent }) => {
    await userEvent.tab();
    await expect(canvas.getByRole('textbox')).toHaveFocus();
    await userEvent.tab();
    await expect(canvas.getByRole('button', { name: 'Back' })).toHaveFocus();
    await userEvent.tab();
    await expect(canvas.getByRole('button', { name: 'Save changes' })).toHaveFocus();
  },
});

export const Narrow = meta.story({
  args: {
    style: { maxWidth: '17rem' },
    children: <>
      <h2>File details</h2>
      <p>buildinginspectionwithannexandfloorplans20261230.pdf</p>
      <p>24 MB</p>
    </>,
  },
});

import { useState } from 'react';
import { expect } from 'storybook/test';
import preview from '../../.storybook/preview';
import { Alert } from './Alert';
import { Button } from './Button';

const meta = preview.meta({ component: Alert, args: { tone: 'info' } });

export const Information = meta.story({ args: { children: 'Your link expires in 24 hours.' } });
export const Success = meta.story({ args: { tone: 'success', children: 'Link copied.' } });
export const Warning = meta.story({
  args: { tone: 'warning', children: 'Starting the download reserves this file for this browser profile. Only this profile can retry.' },
});
export const ErrorState = meta.story({
  name: 'Error',
  args: { tone: 'error', children: 'Upload interrupted. Select the file to try again.' },
});

function Feedback() {
  const [failed, setFailed] = useState(false);
  const [complete, setComplete] = useState(false);
  return <>
    <Alert tone="error" announce="urgent">
      {failed && 'Could not save the new limits. Try again.'}
    </Alert>
    <Alert tone="success" announce="polite">{complete && 'Changes saved.'}</Alert>
    {!complete && <Button onClick={() => {
      setComplete(failed);
      setFailed(!failed);
    }}>{failed ? 'Try again' : 'Save changes'}</Button>}
  </>;
}

export const Recovery = meta.story({
  render: () => <Feedback />,
  play: async ({ canvas, userEvent }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'Save changes' }));
    await expect(canvas.getByRole('alert')).toHaveTextContent('Could not save');
    await userEvent.click(canvas.getByRole('button', { name: 'Try again' }));
    await expect(canvas.getByRole('alert')).toBeEmptyDOMElement();
    await expect(canvas.getByRole('status')).toHaveTextContent('Changes saved.');
  },
});

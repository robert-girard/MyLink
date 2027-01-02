import { useState } from 'react';
import { expect, fireEvent, fn } from 'storybook/test';
import preview from '../../.storybook/preview';
import { FileDropzone } from './FileDropzone';
import { archive, report } from './handoffFixtures';

function transfer(files: unknown[], items: unknown[] = []) {
  return Object.defineProperties(new DataTransfer(), { files: { value: files }, items: { value: items } });
}

const file = new File(['abc'], report.name);
const meta = preview.meta({
  component: FileDropzone,
  args: { maxBytes: 2_500_000_000, onSelect: fn() },
  render: function Picker(args) {
    const [selection, setSelection] = useState<File>();
    return <FileDropzone {...args} file={selection} onSelect={value => {
      setSelection(value);
      args.onSelect(value);
    }} />;
  },
});
export const Empty = meta.story({});
export const Focus = meta.story({
  play: async ({ canvas, userEvent, canvasElement }) => {
    const input = canvasElement.querySelector('input')!;
    const opened = fn((event: Event) => event.preventDefault());
    input.addEventListener('click', opened);
    const button = canvas.getByRole('button', { name: /Select file/ });
    await userEvent.tab();
    await expect(button).toHaveFocus();
    await userEvent.keyboard('{Enter}');
    await expect(opened).toHaveBeenCalledTimes(1);
    await userEvent.click(button);
    button.blur();
    await userEvent.tab();
    await expect(opened).toHaveBeenCalledTimes(2);
    input.removeEventListener('click', opened);
  },
});
export const DragOver = meta.story({
  play: async ({ canvas }) => { await fireEvent.dragOver(canvas.getByRole('button')); },
});
export const Multiple = meta.story({
  play: async ({ canvas, args }) => {
    await fireEvent.drop(canvas.getByRole('button'), { dataTransfer: transfer([file, file]) });
    await expect(canvas.getByRole('alert')).toHaveTextContent('one file');
    await expect(args.onSelect).toHaveBeenCalledWith(undefined);
  },
});
export const Folder = meta.story({
  play: async ({ canvas, args }) => {
    const items = [{ webkitGetAsEntry: () => ({ isDirectory: true }) }];
    await fireEvent.drop(canvas.getByRole('button'), { dataTransfer: transfer([file], items) });
    await expect(canvas.getByRole('alert')).toHaveTextContent('folder');
    await expect(args.onSelect).toHaveBeenCalledWith(undefined);
  },
});
export const TooLarge = meta.story({
  play: async ({ canvas }) => {
    await fireEvent.drop(canvas.getByRole('button'), { dataTransfer: transfer([archive]) });
    await expect(canvas.getByRole('alert')).toHaveTextContent('2.5 GB');
  },
});
export const Selected = meta.story({
  play: async ({ canvas, canvasElement, args, userEvent }) => {
    const target = canvas.getByRole('button');
    await fireEvent.drop(target, { dataTransfer: transfer([archive]) });
    await userEvent.upload(canvasElement.querySelector('input')!, file);
    await expect(canvas.getByText(report.name)).toBeVisible();
    await expect(canvas.getByText('3 bytes')).toBeVisible();
    await expect(canvas.getByRole('alert')).toBeEmptyDOMElement();
    const replacement = { ...archive, size: args.maxBytes };
    await fireEvent.drop(target, { dataTransfer: transfer([replacement]) });
    await expect(canvas.getByText(archive.name)).toBeVisible();
    await expect(canvas.queryByText(report.name)).toBeNull();
    await expect(args.onSelect).toHaveBeenCalledTimes(3);
    await expect(args.onSelect).toHaveBeenLastCalledWith(replacement);
  },
});

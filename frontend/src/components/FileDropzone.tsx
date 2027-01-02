import { useId, useRef, useState } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { FileIcon, FileSummary, formatGB } from './FileSummary';
import { FormField } from './FormField';

interface FileDropzoneProps {
  file?: File;
  maxBytes: number;
  estimate?: string;
  onSelect: (file: File | undefined) => void;
}

export function FileDropzone({ file, maxBytes, estimate, onSelect }: FileDropzoneProps) {
  const picker = useRef<HTMLInputElement>(null);
  const [dragging, setDragging] = useState(false);
  const [error, setError] = useState('');
  const errorId = useId();

  function select(files: FileList, folder = false) {
    const selected = files[0];
    let message = '';
    if (folder || selected?.webkitRelativePath) message = 'Select a file instead of a folder.';
    else if (files.length !== 1) message = 'Select one file at a time.';
    else if (selected.size > maxBytes) message = 'The file exceeds the ' + formatGB(maxBytes) + ' file size limit.';
    setError(message);
    onSelect(message ? undefined : selected);
  }

  return <>
    <FormField label="File">
      {control => <>
        <input {...control} hidden type="file" ref={picker} onChange={({ currentTarget }) => {
          if (currentTarget.files?.length) select(currentTarget.files);
          currentTarget.value = '';
        }} />
        <Button variant="secondary" className="ml-drop"
          aria-describedby={error ? errorId : undefined}
          data-dragging={dragging} onClick={() => picker.current?.click()}
          onDragOver={event => { event.preventDefault(); setDragging(true); }}
          onDragLeave={() => setDragging(false)}
          onDrop={event => {
            event.preventDefault();
            setDragging(false);
            const { items, files } = event.dataTransfer;
            select(files, Array.from(items).some(item => item.webkitGetAsEntry?.()?.isDirectory));
          }}>
          {file ? <FileSummary file={file} estimate={estimate ?? null} />
            : <span><FileIcon />Drag a file here</span>}
          <span className="ml-drop__select">Select file</span>
        </Button>
      </>}
    </FormField>
    <Alert id={errorId} tone="error" announce="urgent">{error}</Alert>
  </>;
}

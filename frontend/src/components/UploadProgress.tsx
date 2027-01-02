import { Alert } from './Alert';
import { Button } from './Button';
import { FileSummary, type FileDetails } from './FileSummary';
import { ProgressBar } from './ProgressBar';

interface UploadProgressProps {
  file: FileDetails;
  sent?: number;
  remaining?: string;
  state: 'uploading' | 'canceling' | 'canceled' | 'interrupted' | 'complete';
  onCancel: () => void;
  onRetry?: () => void;
}

export function UploadProgress({ file, sent, remaining, state, onCancel, onRetry }: UploadProgressProps) {
  const percent = sent !== undefined && file.size > 0 ? Math.floor(100 * sent / file.size) : undefined;
  return <div className="ml-handoff">
    <FileSummary file={file} />
    {(state === 'uploading' || state === 'canceling') && <>
      <ProgressBar label="Upload progress" percent={percent} />
      <p>{remaining ?? 'No estimate available'}</p>
      <Button variant="destructive" pending={state === 'canceling'} onClick={onCancel}>Cancel upload</Button>
    </>}
    <div role="status">
      {state === 'canceling' && 'Canceling upload…'}
      {state === 'canceled' && 'Upload canceled.'}
      {state === 'complete' && 'Upload complete.'}
      {state === 'interrupted' && <Alert tone="error">
        Upload interrupted. {onRetry ? 'Check your connection and try again.' : 'Select the file to try again.'}
      </Alert>}
    </div>
    {state === 'interrupted' && onRetry && <Button onClick={onRetry}>Try again</Button>}
  </div>;
}

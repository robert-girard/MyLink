import { Alert } from './Alert';
import { Button } from './Button';
import { FileSummary, type FileDetails } from './FileSummary';
import { Panel } from './Panel';
import { StatusBadge } from './StatusBadge';

type DownloadPanelProps =
  | { state: 'protected' | 'unavailable' }
  | { state: 'ready' | 'pending' | 'active' | 'sent'; file: FileDetails; onDownload?: () => void };

export function DownloadPanel(props: DownloadPanelProps) {
  const { state } = props;
  if (!('file' in props) || state === 'protected' || state === 'unavailable') {
    return <Panel>{state === 'protected'
      ? 'Enter the password to see this file.'
      : <Alert tone="error" announce="urgent">This link is unavailable.</Alert>}</Panel>;
  }
  return <Panel>
    <FileSummary file={props.file} />
    <div role="status">
      {state === 'pending' && 'Starting download…'}
      {state === 'active' && <StatusBadge tone="info">Downloading</StatusBadge>}
      {state === 'sent' && <StatusBadge tone="success">File sent</StatusBadge>}
    </div>
    {state !== 'sent' && <>
      <Alert tone="warning">Starting the download reserves this file for this browser profile. Only this profile can retry.</Alert>
      {!props.onDownload && <p>Downloads are not available in this build.</p>}
      <Button disabled={!props.onDownload} onClick={props.onDownload} pending={state !== 'ready'}>Download</Button>
    </>}
  </Panel>;
}

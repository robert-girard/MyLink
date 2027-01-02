import { useState, type SubmitEvent } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { DownloadPanel } from './DownloadPanel';
import type { FileDetails } from './FileSummary';
import { Panel } from './Panel';
import { PasswordDelay } from './PasswordDelay';
import { PasswordInput } from './PasswordInput';
import { RetryPanel } from './RetryPanel';
import './transfer-pages.css';

export type Recipient =
  | { state: 'loading' | 'unavailable' }
  | { state: 'protected'; deadline?: number }
  | { state: 'ready' | 'pending' | 'active' | 'sent'; file: FileDetails }
  | { state: 'retry'; remaining: number; deadline: number; outcome: 'sent' | 'interrupted' };

interface ReceivePageProps {
  recipient: Recipient;
  onUnlock: (password: string) => Promise<void>;
  onDownload?: () => void;
  onRetry?: () => void;
  now?: () => number;
}

export function ReceivePage({ recipient, onUnlock, onDownload, onRetry, now = Date.now }: ReceivePageProps) {
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  const [elapsed, setElapsed] = useState<number>();
  const deadline = recipient.state === 'protected' ? recipient.deadline : undefined;
  const delayed = deadline !== undefined && elapsed !== deadline && deadline > now();

  async function unlock(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending || delayed) return;
    const form = event.currentTarget;
    const password = String(new FormData(form).get('password'));
    setPending(true);
    setFailed(false);
    try {
      await onUnlock(password);
      form.reset();
    } catch {
      setFailed(true);
    } finally {
      setPending(false);
    }
  }

  switch (recipient.state) {
    case 'loading': return <p role="status">Checking link…</p>;
    case 'unavailable': return <DownloadPanel state="unavailable" />;
    case 'protected': return <Panel>
      <form className="ml-transfer-form" onSubmit={unlock}>
        <p>Enter the password to see this file.</p>
        <PasswordInput label="Password" autoComplete="current-password" name="password"
          required readOnly={pending} />
        {deadline !== undefined && <PasswordDelay deadline={deadline} now={now}
          onExpire={() => setElapsed(deadline)} />}
        {failed && <Alert tone="error" announce="urgent">Could not check the password. Try again.</Alert>}
        <Button type="submit" disabled={delayed} pending={pending}>Unlock</Button>
        {pending && <p role="status">Checking password…</p>}
      </form>
    </Panel>;
    case 'retry': return onRetry ? <Panel>
      <RetryPanel {...recipient} state="available" now={now} onRetry={onRetry} />
    </Panel> : <DownloadPanel state="unavailable" />;
    default: return <DownloadPanel state={recipient.state} file={recipient.file} onDownload={onDownload} />;
  }
}

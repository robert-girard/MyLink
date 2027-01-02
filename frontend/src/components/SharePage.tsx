import { useEffect, useRef, useState, type SubmitEvent } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { FileDropzone } from './FileDropzone';
import { Panel } from './Panel';
import { PasswordInput } from './PasswordInput';
import { Select } from './Select';
import { ShareLink } from './ShareLink';
import { TextInput } from './TextInput';
import { UploadProgress } from './UploadProgress';
import './transfer-pages.css';

export interface Limits {
  file_bytes: number;
  lifetime_seconds: number;
}

export interface Selection {
  file: File;
  password?: string;
  reference?: string;
  lifetime_seconds: number;
}

export interface Progress {
  sent?: number;
  remaining?: string;
}

export interface Publication {
  id: string;
  url: string;
  expiresAt: number;
}

export type Upload = (selection: Selection, progress: (value: Progress) => void,
  signal: AbortSignal) => Promise<Publication | { error: string }>;

interface SharePageProps {
  limits: Limits;
  onUpload: Upload;
  copy?: (url: string) => Promise<void>;
  share?: (data: ShareData) => Promise<void>;
}

function duration(seconds: number) {
  const [value, unit] = seconds % 3600 === 0 ? [seconds / 3600, 'hour']
    : seconds % 60 === 0 ? [seconds / 60, 'minute'] : [seconds, 'second'];
  return value + ' ' + unit + (value === 1 ? '' : 's');
}

export function SharePage({ limits, onUpload, copy, share }: SharePageProps) {
  const [file, setFile] = useState<File>();
  const [reference, setReference] = useState('');
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [lifetime, setLifetime] = useState(limits.lifetime_seconds);
  const [progress, setProgress] = useState<Progress>();
  const [result, setResult] = useState<Publication>();
  const [canceling, setCanceling] = useState(false);
  const [error, setError] = useState('');
  const [canceled, setCanceled] = useState(false);
  const active = useRef<AbortController | null>(null);
  const transfer = useRef<HTMLDivElement>(null);
  const uploading = !!progress;

  useEffect(() => () => active.current?.abort(), []);
  useEffect(() => {
    if (uploading || result || canceled || error) {
      transfer.current?.focus({ preventScroll: true });
      transfer.current?.scrollIntoView({ block: 'start' });
    }
  }, [uploading, result, canceled, error]);

  const referenceError = Array.from(reference).length > 100 ? 'Use at most 100 characters.' : '';
  const passwordError = new TextEncoder().encode(password).length > 1024 ? 'Use at most 1,024 UTF-8 bytes.' : '';
  const mismatch = confirm !== password;
  const valid = file && !mismatch && !referenceError && !passwordError &&
    lifetime > 0 && lifetime <= limits.lifetime_seconds;

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!file || !valid || active.current) return;
    const controller = new AbortController();
    active.current = controller;
    setError('');
    setCanceled(false);
    setProgress({});
    try {
      const response = await onUpload({
        file, password: password || undefined, reference: reference || undefined, lifetime_seconds: lifetime,
      }, setProgress, controller.signal);
      if ('error' in response) setError(response.error);
      else {
        setResult(response);
        setPassword('');
        setConfirm('');
        setReference('');
        setFile(undefined);
        setLifetime(limits.lifetime_seconds);
      }
    } catch {
      if (controller.signal.aborted) setCanceled(true);
      else setError('Upload interrupted. Check your connection and select Share to try again.');
    } finally {
      active.current = null;
      setProgress(undefined);
      setCanceling(false);
    }
  }

  return <Panel className="ml-transfer" ref={transfer} tabIndex={-1}>
    {result ? <>
      <ShareLink url={result.url} expiresAt={result.expiresAt} copy={copy} share={share} />
      <div className="ml-share-id"><strong>Share ID</strong><p>{result.id}</p></div>
      <Button variant="secondary" onClick={() => setResult(undefined)}>Share another file</Button>
    </> : progress && file ?
      <UploadProgress file={file} {...progress} state={canceling ? 'canceling' : 'uploading'}
        onCancel={() => { setCanceling(true); active.current?.abort(); }} />
    : <form className="ml-transfer-form" onSubmit={submit}>
      {error && <Alert tone="error" announce="urgent">{error}</Alert>}
      {canceled && <Alert tone="info" announce="polite">Upload canceled. No link was created.</Alert>}
      <FileDropzone file={file} maxBytes={limits.file_bytes} onSelect={selection => {
        setError('');
        setCanceled(false);
        setFile(selection);
      }} />
      {file && <>
        <TextInput label="Private reference (optional)" autoComplete="off" value={reference}
          hint="Only you can see this label. It stays in your history after the file is deleted."
          error={referenceError} onChange={event => setReference(event.target.value)} />
        <PasswordInput label="Password (optional)" autoComplete="new-password" value={password}
          error={passwordError} onChange={event => setPassword(event.target.value)} />
        {(password || confirm) && <PasswordInput label="Confirm password" autoComplete="new-password"
          value={confirm} required error={mismatch && confirm ? 'Passwords must match.' : ''}
          onChange={event => setConfirm(event.target.value)} />}
        <Select label="Link lifetime" value={lifetime} onChange={event => setLifetime(Number(event.target.value))}>
          {[900, 3600, 21600, 43200].filter(seconds => seconds < limits.lifetime_seconds)
            .map(seconds => <option key={seconds} value={seconds}>{duration(seconds)}</option>)}
          <option value={limits.lifetime_seconds}>{duration(limits.lifetime_seconds)} (maximum)</option>
        </Select>
        <Button type="submit" disabled={!valid}>Share</Button>
      </>}
    </form>}
  </Panel>;
}

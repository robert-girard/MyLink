import { useState } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import './handoff.css';

interface ShareLinkProps {
  url: string;
  expiresAt: number;
  copy?: (url: string) => Promise<void>;
  share?: (data: ShareData) => Promise<void>;
}

export function ShareLink(props: ShareLinkProps) {
  return <LinkActions key={props.url} {...props} />;
}

function LinkActions({ url, expiresAt, copy = text => navigator.clipboard.writeText(text), share }: ShareLinkProps) {
  const [pending, setPending] = useState(false);
  const [message, setMessage] = useState('');
  async function send(device: boolean) {
    setPending(true);
    setMessage('');
    try {
      if (device && share) await share({ url });
      else {
        await copy(url);
        setMessage('Link copied');
      }
    } catch (error) {
      if (!device || !(error instanceof DOMException && error.name === 'AbortError')) {
        setMessage(device ? 'Sharing failed. Copy the link instead.' : 'Select the link and copy it manually.');
      }
    } finally {
      setPending(false);
    }
  }
  return <div className="ml-handoff">
    <h2>Link ready</h2>
    <span className="ml-url" dir="ltr">{url}</span>
    <p>Expires <time dateTime={new Date(expiresAt).toISOString()}>{new Date(expiresAt).toUTCString()}</time></p>
    <div className="ml-link-actions">
      <Button pending={pending} onClick={() => send(false)}>Copy link</Button>
      {share && <Button pending={pending} variant="secondary" onClick={() => send(true)}>Share link</Button>}
    </div>
    <Alert tone={message === 'Link copied' ? 'success' : 'error'} announce="polite">{message}</Alert>
  </div>;
}

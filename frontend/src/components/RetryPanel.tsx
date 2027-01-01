import { useState } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { Countdown } from './Countdown';
import { StatusBadge } from './StatusBadge';
import './handoff.css';

interface RetryPanelProps {
  state: 'available' | 'pending' | 'rejected' | 'active' | 'unavailable' | 'canceled';
  outcome: 'sent' | 'interrupted';
  remaining: number;
  /** Effective server deadline, already capped by link expiry. */
  deadline: number;
  now?: () => number;
  onRetry: () => void;
}

export function RetryPanel({ state, outcome, remaining, deadline, now = Date.now, onRetry }: RetryPanelProps) {
  const [expired, setExpired] = useState<number>();
  const count = remaining + (remaining === 1 ? ' retry remaining' : ' retries remaining');
  if (state === 'active') return <div role="status"><StatusBadge tone="info">Downloading</StatusBadge> {count}</div>;
  if (state === 'unavailable' || state === 'canceled' || remaining <= 0 || expired === deadline || now() >= deadline) {
    return <Alert tone="info" announce="polite">Retry unavailable.</Alert>;
  }
  return <div className="ml-handoff">
    <StatusBadge tone={outcome === 'sent' ? 'success' : 'error'}>
      {outcome === 'sent' ? 'File sent' : 'Download interrupted'}
    </StatusBadge>
    <p>Retry within <Countdown deadline={deadline} now={now} onExpire={() => setExpired(deadline)} /></p>
    <p>{count}</p>
    <Alert tone="error" announce="urgent">{state === 'rejected' && 'Retry failed. Try again before time runs out.'}</Alert>
    <Button pending={state === 'pending'} onClick={() => {
      if (now() < deadline) onRetry();
      else setExpired(deadline);
    }}>Retry</Button>
  </div>;
}

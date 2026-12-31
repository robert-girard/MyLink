import { useState } from 'react';
import { Alert } from './Alert';
import { Countdown } from './Countdown';

interface PasswordDelayProps {
  deadline: number;
  now?: () => number;
  onExpire: () => void;
}

export function PasswordDelay({ deadline, now = Date.now, onExpire }: PasswordDelayProps) {
  const [expired, setExpired] = useState<number>();
  const ready = expired === deadline;
  return (
    <Alert tone={ready ? 'info' : 'error'}>
      <span role={ready ? 'status' : 'alert'}>{ready ? 'You can try again now.' : 'Check your details. Try again in'}</span>
      {' '}<Countdown deadline={deadline} now={now} onExpire={() => {
        setExpired(deadline);
        onExpire();
      }} />
    </Alert>
  );
}

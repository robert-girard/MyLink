import { useEffect, useEffectEvent, useRef, useState } from 'react';
import './Countdown.css';

interface CountdownProps {
  /** Absolute deadline and current time in milliseconds, using the same server clock. */
  deadline: number;
  now?: () => number;
  onExpire?: () => void;
}

function formatTime(total: number) {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total / 60) % 60;
  const seconds = total % 60;
  const display = (hours ? [hours, minutes, seconds] : [minutes, seconds])
    .map(part => String(part).padStart(2, '0')).join(':');
  const unit = (count: number, name: string) => `${count} ${name}${count === 1 ? '' : 's'}`;
  const label = [
    hours && unit(hours, 'hour'),
    minutes && unit(minutes, 'minute'),
    (seconds || total === 0) && unit(seconds, 'second'),
  ].filter(Boolean).join(' ');
  return { display, label };
}

export function Countdown({ deadline, now = Date.now, onExpire }: CountdownProps) {
  const [current, setCurrent] = useState(now);
  const expired = useRef<number | null>(null);
  const notify = useEffectEvent(() => onExpire?.());

  useEffect(() => {
    let timeout: number;
    function refresh() {
      window.clearTimeout(timeout);
      const time = now();
      setCurrent(time);
      const remaining = deadline - time;
      if (remaining > 0) {
        timeout = window.setTimeout(refresh, remaining % 1000 || 1000);
      } else if (expired.current !== deadline) {
        expired.current = deadline;
        notify();
      }
    }

    refresh();
    document.addEventListener('visibilitychange', refresh);
    window.addEventListener('pageshow', refresh);
    return () => {
      window.clearTimeout(timeout);
      document.removeEventListener('visibilitychange', refresh);
      window.removeEventListener('pageshow', refresh);
    };
  }, [deadline, now]);

  const { display, label } = formatTime(Math.max(0, Math.ceil((deadline - current) / 1000)));
  return (
    <span className="ml-countdown" role="timer" aria-live="off" aria-label={label}>
      <span aria-hidden="true">{display}</span>
    </span>
  );
}

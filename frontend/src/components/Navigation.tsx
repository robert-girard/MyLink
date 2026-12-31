import { useId, useRef, useState } from 'react';
import { Button } from './Button';
import './Navigation.css';

export type Role = 'sender' | 'admin' | 'root';
const sender = ['Share', 'My shares'];
const administration = ['All shares', 'Accounts', 'Settings', 'Event history'];

export function destinations(role: Role) {
  return role === 'admin' || role === 'root' ? [...sender, ...administration] : sender;
}

export function fragment(label: string) {
  return '#' + label.toLowerCase().replaceAll(' ', '-');
}

interface NavigationProps {
  role?: Role;
  current?: string;
  onSignOut?: () => void;
  pending?: boolean;
}

export function Navigation({ role, current, onSignOut, pending }: NavigationProps) {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const id = useId();

  function dismiss() {
    setOpen(false);
    trigger.current?.focus();
  }

  return (
    <header className="ml-header" onKeyDown={event => {
      if (event.key === 'Escape' && open) dismiss();
    }}>
      <div className="ml-header-inner">
        {role && <a className="ml-skip" href="#main">Skip to content</a>}
        <strong className="ml-brand">
          <svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" fill="none"
            stroke="currentColor" strokeWidth="2" strokeLinecap="round">
            <path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-2 2M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l2-2"/>
          </svg>
          MyLink
        </strong>
        {role && <>
          <Button className="ml-menu" variant="tertiary" ref={trigger} aria-controls={id}
            aria-expanded={open} onClick={() => open ? dismiss() : setOpen(true)}>
            {open ? 'Close menu' : 'Menu'}
          </Button>
          <nav aria-label="Main" id={id} data-open={open}>
            {destinations(role).map(label => (
              <a key={label} aria-current={current === label ? 'page' : undefined}
                href={fragment(label)} onClick={() => setOpen(false)}>{label}</a>
            ))}
            <Button variant="tertiary" pending={pending} onClick={onSignOut}>Sign out</Button>
          </nav>
        </>}
      </div>
    </header>
  );
}

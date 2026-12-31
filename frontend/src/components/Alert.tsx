import type { ReactNode } from 'react';
import './feedback.css';

const icons = {
  info: 'M10 9v5 M10 6v.1',
  success: 'M6 10l3 3 5-6',
  warning: 'M10 6v5 M10 14v.1',
  error: 'M7 7l6 6 M7 13l6-6',
};

interface AlertProps {
  tone: keyof typeof icons;
  children?: ReactNode;
  announce?: 'polite' | 'urgent';
  id?: string;
}

export function Alert({ tone, children, announce, id }: AlertProps) {
  const role = announce === 'urgent' ? 'alert' : announce === 'polite' ? 'status' : undefined;
  return (
    <div id={id} role={role} className={`ml-alert ml-tone-${tone}`}>
      {children && <>
        <svg aria-hidden="true" viewBox="0 0 20 20" fill="none" stroke="currentColor"
          strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
          <circle cx="10" cy="10" r="8.5" />
          <path d={icons[tone]} />
        </svg>
        <div>{children}</div>
      </>}
    </div>
  );
}

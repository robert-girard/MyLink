import './feedback.css';

interface StatusBadgeProps {
  tone: 'info' | 'success' | 'warning' | 'error' | 'muted';
  children: string;
}

export function StatusBadge({ tone, children }: StatusBadgeProps) {
  return <span className={`ml-status ml-tone-${tone}`}>{children}</span>;
}

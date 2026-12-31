import { useId } from 'react';
import { Button } from './Button';
import './EmptyState.css';

interface EmptyStateProps {
  heading: string;
  description: string;
  action?: { label: string; onClick: () => void };
}

export function EmptyState({ heading, description, action }: EmptyStateProps) {
  const id = useId();
  return (
    <section className="ml-empty" aria-labelledby={id}>
      <h2 id={id}>{heading}</h2>
      <p>{description}</p>
      {action && <Button onClick={action.onClick}>{action.label}</Button>}
    </section>
  );
}

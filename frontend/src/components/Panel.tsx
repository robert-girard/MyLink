import type { ComponentPropsWithRef } from 'react';
import './Panel.css';

export function Panel({ className = '', ...props }: ComponentPropsWithRef<'div'>) {
  return <div {...props} className={`ml-panel ${className}`} />;
}

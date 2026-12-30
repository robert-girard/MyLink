import type { ComponentPropsWithRef } from 'react';
import './Button.css';

export interface ButtonProps extends ComponentPropsWithRef<'button'> {
  variant?: 'primary' | 'secondary' | 'tertiary' | 'destructive' | 'confirm';
  pending?: boolean;
}

export function Button({
  variant = 'primary', pending = false, disabled, type = 'button', className = '', ...props
}: ButtonProps) {
  return (
    <button
      {...props}
      type={type}
      className={`ml-button ml-button--${variant} ${className}`}
      disabled={disabled || pending}
      aria-busy={pending || undefined}
    />
  );
}

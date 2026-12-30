import { useId, type ReactNode } from 'react';
import './FormField.css';

export interface FieldProps {
  id?: string;
  label: string;
  hint?: string;
  error?: string;
  required?: boolean;
}

interface ControlProps {
  id: string;
  required?: boolean;
  'aria-describedby'?: string;
  'aria-invalid'?: true;
}

interface FormFieldProps extends FieldProps {
  children: (control: ControlProps) => ReactNode;
  inline?: boolean;
}

export function FormField({ label, id, hint, error, required, children, inline }: FormFieldProps) {
  const generated = useId();
  const controlId = id ?? generated;
  const hintId = hint ? controlId + '-hint' : undefined;
  const errorId = error ? controlId + '-error' : undefined;
  const input = children({
    id: controlId,
    required,
    'aria-describedby': [hintId, errorId].filter(Boolean).join(' ') || undefined,
    'aria-invalid': error ? true : undefined,
  });

  return (
    <div className="ml-field">
      <label className={inline ? 'ml-field__inline' : undefined} htmlFor={controlId}>
        {inline && input}
        {label}{required && ' (required)'}
      </label>
      {!inline && input}
      {hint && <p id={hintId}>{hint}</p>}
      {error && <p className="ml-field__error" id={errorId}>{error}</p>}
    </div>
  );
}

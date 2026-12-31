import type { ComponentPropsWithRef, ReactNode } from 'react';
import { FormField, type FieldProps } from './FormField';

export interface TextInputProps extends FieldProps, Omit<ComponentPropsWithRef<'input'>, keyof FieldProps | 'autoComplete'> {
  autoComplete?: string;
  action?: ReactNode;
  type?: 'text' | 'number' | 'password' | 'email' | 'url' | 'search' | 'tel';
}

export function TextInput({ action, id, label, hint, error, required, type = 'text', ...props }: TextInputProps) {
  return (
    <FormField {...{ id, label, hint, error, required }}>
      {control => {
        const input = <input {...props} {...control} type={type} />;
        return action ? <div className="ml-input-group">{input}{action}</div> : input;
      }}
    </FormField>
  );
}

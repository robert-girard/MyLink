import type { ComponentPropsWithRef } from 'react';
import { FormField, type FieldProps } from './FormField';

export interface TextInputProps extends FieldProps, Omit<ComponentPropsWithRef<'input'>, keyof FieldProps | 'autoComplete'> {
  autoComplete?: string;
  type?: 'text' | 'number' | 'password' | 'email' | 'url' | 'search' | 'tel';
}

export function TextInput({ id, label, hint, error, required, type = 'text', ...props }: TextInputProps) {
  return (
    <FormField {...{ id, label, hint, error, required }}>
      {control => <input {...props} {...control} type={type} />}
    </FormField>
  );
}

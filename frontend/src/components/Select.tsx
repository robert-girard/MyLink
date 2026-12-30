import type { ComponentPropsWithRef } from 'react';
import { FormField, type FieldProps } from './FormField';

interface SelectProps extends FieldProps, Omit<ComponentPropsWithRef<'select'>, keyof FieldProps | 'autoComplete'> {
  autoComplete?: string;
}

export function Select({ id, label, hint, error, required, ...props }: SelectProps) {
  return (
    <FormField {...{ id, label, hint, error, required }}>
      {control => <select {...props} {...control} />}
    </FormField>
  );
}

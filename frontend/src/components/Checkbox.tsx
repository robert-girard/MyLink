import type { ComponentPropsWithRef } from 'react';
import { FormField, type FieldProps } from './FormField';
import './Checkbox.css';

interface CheckboxProps extends FieldProps, Pick<ComponentPropsWithRef<'input'>,
  'ref' | 'name' | 'value' | 'disabled' | 'checked' | 'defaultChecked' | 'onChange' | 'onBlur'> {}

export function Checkbox({ id, label, hint, error, required, ...props }: CheckboxProps) {
  return (
    <FormField inline {...{ id, label, hint, error, required }}>
      {control => <input {...props} {...control} type="checkbox" />}
    </FormField>
  );
}

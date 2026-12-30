import { useRef, useState } from 'react';
import { Button } from './Button';
import { TextInput, type TextInputProps } from './TextInput';
import './PasswordInput.css';

interface PasswordInputProps extends Omit<TextInputProps, 'type' | 'ref' | 'autoComplete' | 'action'> {
  autoComplete: 'current-password' | 'new-password';
}

export function PasswordInput(props: PasswordInputProps) {
  const [visible, setVisible] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const action = visible ? 'Hide' : 'Show';

  function toggle() {
    const field = input.current;
    if (!field) return;
    const { selectionStart, selectionEnd, selectionDirection } = field;
    setVisible(value => !value);
    requestAnimationFrame(() => {
      field.setSelectionRange(selectionStart, selectionEnd, selectionDirection ?? undefined);
    });
  }

  return (
    <TextInput
      {...props}
      ref={input}
      type={visible ? 'text' : 'password'}
      action={
        <Button
          className="ml-password-toggle"
          variant="tertiary"
          disabled={props.disabled}
          aria-label={`${action} ${props.label}`}
          onMouseDown={event => event.preventDefault()}
          onClick={toggle}
        >
          {action}
        </Button>
      }
    />
  );
}

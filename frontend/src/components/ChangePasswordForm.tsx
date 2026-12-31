import { useEffect, useRef, useState, type SubmitEvent } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { PasswordInput } from './PasswordInput';
import './identity.css';

interface ChangeProps {
  account: string;
  onChangePassword: (password: string) => Promise<string | void>;
}

export function ChangePasswordForm({ account, onChangePassword }: ChangeProps) {
  const [invalid, setInvalid] = useState<{ password?: string; confirmation?: string }>({});
  const [pending, setPending] = useState(false);
  const [error, setError] = useState(false);

  const formRef = useRef<HTMLFormElement>(null);

  useEffect(() => {
    formRef.current?.querySelector<HTMLInputElement>('input[aria-invalid]')?.focus();
  }, [invalid]);

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const form = event.currentTarget;
    const data = new FormData(form);
    const password = String(data.get('password'));
    const confirmation = String(data.get('confirmation'));
    function reject(field: 'password' | 'confirmation', message: string) {
      setInvalid({ [field]: message });
    }
    setError(false);
    if ([...password].length < 15) return reject('password', 'Enter at least 15 characters.');
    if (new TextEncoder().encode(password).length > 1024) {
      return reject('password', 'Use a shorter password of at most 1024 bytes.');
    }
    if (!confirmation) return reject('confirmation', 'Confirm your new password.');
    if (password !== confirmation) return reject('confirmation', 'Passwords must match.');
    setInvalid({});
    setPending(true);
    try {
      const message = await onChangePassword(password);
      if (message) reject('password', message);
    } catch {
      setError(true);
    } finally {
      setPending(false);
    }
  }

  return (
    <form ref={formRef} className="ml-identity" noValidate onSubmit={submit}>
      <p>Replace the temporary password for <strong>{account}</strong> to continue.</p>
      <input type="hidden" name="username" autoComplete="username" value={account} />
      <PasswordInput label="New password" name="password" hint="Use at least 15 characters."
        autoComplete="new-password" required readOnly={pending} error={invalid.password} />
      <PasswordInput label="Confirm password" name="confirmation" autoComplete="new-password"
        required readOnly={pending} error={invalid.confirmation} />
      {error && <Alert tone="error" announce="urgent">Could not save your password. Try again.</Alert>}
      <Button pending={pending} type="submit">Change password</Button>
      {pending && <p role="status">Saving password…</p>}
    </form>
  );
}

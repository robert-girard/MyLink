import { useState, type SubmitEvent } from 'react';
import { Alert } from './Alert';
import { Button } from './Button';
import { PasswordDelay } from './PasswordDelay';
import { PasswordInput } from './PasswordInput';
import { TextInput } from './TextInput';
import './identity.css';

export interface Delay {
  name: string;
  deadline: number;
}

interface LoginProps {
  initialDelay?: Delay;
  now?: () => number;
  onLogin: (name: string, password: string) => Promise<Delay | void>;
}

export function LoginForm({ initialDelay, now = Date.now, onLogin }: LoginProps) {
  const [name, setName] = useState(initialDelay?.name ?? '');
  const [delay, setDelay] = useState(initialDelay);
  const [expired, setExpired] = useState(false);
  const [error, setError] = useState('');
  const [pending, setPending] = useState(false);
  const active = delay?.name === name ? delay : undefined;

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending || (active && !expired)) return;
    const data = new FormData(event.currentTarget);
    const account = String(data.get('name'));
    setError('');
    setPending(true);
    try {
      const result = await onLogin(account, String(data.get('password')));
      if (result) {
        setName(account);
        setExpired(false);
        setDelay(result);
      }
    } catch {
      setError('Could not sign in. Check your account name and connection, then try again.');
    } finally {
      setPending(false);
    }
  }

  return (
    <form className="ml-identity" onSubmit={submit}>
      <TextInput label="Account name" autoComplete="username" autoCapitalize="none"
        spellCheck={false} name="name" defaultValue={initialDelay?.name}
        onChange={event => setName(event.target.value)} required readOnly={pending} />
      <PasswordInput label="Password" name="password" autoComplete="current-password"
        required readOnly={pending} />
      {active && <PasswordDelay deadline={active.deadline} now={now} onExpire={() => setExpired(true)} />}
      {error && <Alert announce="urgent" tone="error">{error}</Alert>}
      <Button type="submit" pending={pending} disabled={!!active && !expired}>Sign in</Button>
      {pending && <p role="status">Signing in…</p>}
    </form>
  );
}

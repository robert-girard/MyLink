import type { Role } from './components/Navigation';
import type { Delay } from './components/LoginForm';

export interface Session {
  id: number;
  name: string;
  role: Role;
  temporary: boolean;
}

interface InitialState {
  session?: Session;
  delay?: Delay;
}

function post(path: string, body: object) {
  return fetch('/api/' + path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'X-MyLink': '1' },
    body: JSON.stringify(body),
  });
}

async function read<T>(response: Response): Promise<T> {
  if (!response.ok) throw new Error('Request failed');
  return response.json();
}

async function deadline(name: string, response: Response): Promise<Delay> {
  const { now, deadline } = await response.json();
  return { name, deadline: Date.now() + Math.max(0, deadline - now) };
}

// The server owns the timer. The tab remembers only which name to ask about.
const attempted = 'mylink.attempted';
function remember(name?: string) {
  try {
    if (name) sessionStorage.setItem(attempted, name);
    else sessionStorage.removeItem(attempted);
  } catch {
    // Storage may be disabled. The server still enforces every delay.
  }
}

export async function restore(): Promise<InitialState> {
  const response = await fetch('/api/session');
  if (response.status !== 401) return { session: await read<Session>(response) };
  let name;
  try {
    name = sessionStorage.getItem(attempted);
  } catch {
    return {};
  }
  if (name) {
    const result = await post('delay', { name });
    if (result.ok) {
      const delay = await deadline(name, result);
      if (delay.deadline > Date.now()) return { delay };
    }
    remember();
  }
  return {};
}

export async function login(name: string, password: string, success: (session: Session) => void) {
  const response = await post('login', { name, password });
  if (response.status === 429) {
    remember(name);
    return deadline(name, response);
  }
  const session = await read<Session>(response);
  remember();
  success(session);
}

export async function replace(password: string, success: (session?: Session) => void) {
  const response = await post('password', { password });
  if (response.status === 422) return 'Choose a password different from your temporary password.';
  if (response.status === 401) return success();
  success(await read<Session>(response));
}

export async function logout() {
  const result = await post('logout', {});
  if (!result.ok) throw new Error('Sign out failed');
}

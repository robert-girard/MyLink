import { useEffect, useRef, useState } from 'react';
import { Alert } from './components/Alert';
import { Button } from './components/Button';
import { ChangePasswordForm } from './components/ChangePasswordForm';
import { LoginForm, type Delay } from './components/LoginForm';
import { destinations, fragment, Navigation } from './components/Navigation';
import { RecipientRoute, SenderRoute } from './TransferRoutes';
import { Panel } from './components/Panel';
import { login, logout, replace, restore, type Session } from './identity';

export default function App() {
  // Android can keep the old scroll position when rotation resizes the keyboard.
  useEffect(() => {
    const viewport = window.visualViewport;
    let frame: number;
    function revealField() {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const field = document.activeElement;
        if (!(field instanceof HTMLInputElement)) return;
        const bounds = field.getBoundingClientRect();
        const top = viewport?.offsetTop ?? 0;
        const bottom = top + (viewport?.height ?? innerHeight);
        if (bounds.top < top || bounds.bottom > bottom) {
          field.scrollIntoView({ block: 'center', inline: 'nearest' });
        }
      });
    }
    window.addEventListener('resize', revealField);
    viewport?.addEventListener('resize', revealField);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('resize', revealField);
      viewport?.removeEventListener('resize', revealField);
    };
  }, []);

  return /^\/[a-z]+(?:-[a-z]+){2,4}$/.test(location.pathname)
    ? <RecipientRoute route={location.pathname} />
    : <AccountRoute />;
}

function AccountRoute() {
  const [session, setSession] = useState<Session>();
  const [delay, setDelay] = useState<Delay>();
  const [loading, setLoading] = useState(true);
  const [failed, setFailed] = useState(false);
  const [changing, setChanging] = useState(false);
  const [signingOut, setSigningOut] = useState(false);
  const [message, setMessage] = useState('');
  const [hash, setHash] = useState(location.hash);
  const heading = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    let ignore = false;
    restore().then(result => {
      if (ignore) return;
      setSession(result.session);
      setDelay(result.delay);
      setLoading(false);
    }).catch(() => {
      if (!ignore) setFailed(true);
    });
    return () => { ignore = true; };
  }, []);

  function signedIn(account?: Session) {
    setSession(account);
    setDelay(undefined);
    setMessage(account ? '' : 'Your session ended. Sign in again.');
  }

  useEffect(() => {
    if (!session || session.temporary) return;
    let ignore = false;
    async function recheck() {
      try {
        const result = await restore();
        if (!ignore) {
          if (location.hash !== '#main') setHash(location.hash);
          signedIn(result.session);
        }
      } catch {
        if (!ignore) setMessage('Unable to check your session. Reload to try again.');
      }
    }
    function navigate() {
      if (location.hash !== '#main') void recheck();
    }
    window.addEventListener('hashchange', navigate);
    window.addEventListener('focus', recheck);
    return () => {
      ignore = true;
      window.removeEventListener('hashchange', navigate);
      window.removeEventListener('focus', recheck);
    };
  }, [session]);

  async function changePassword(password: string) {
    if (signingOut) return;
    setChanging(true);
    try {
      return await replace(password, signedIn);
    } finally {
      setChanging(false);
    }
  }

  async function signOut() {
    setSigningOut(true);
    try {
      await logout();
      history.replaceState(null, '', location.pathname);
      setHash('');
      setSession(undefined);
      setMessage('');
    } catch {
      setMessage('Could not sign out. Check your connection and try again.');
    } finally {
      setSigningOut(false);
    }
  }

  const role = session && !session.temporary ? session.role : undefined;
  const current = role && (destinations(role).find(label => fragment(label) === hash) ?? 'Share');
  const title = current || (session ? 'Change password' : 'Sign in');

  useEffect(() => {
    document.title = title + ' · MyLink';
    heading.current?.focus();
  }, [title, loading]);

  if (loading) return <main className="app-shell">
    {failed ? <>
      <Alert tone="error" announce="urgent">Could not reach MyLink.</Alert>
      <Button onClick={() => location.reload()}>Try again</Button>
    </> : <p role="status">Checking your session…</p>}
  </main>;

  return <>
    <Navigation role={role} current={current} onSignOut={signOut} pending={signingOut} />
    <main id="main" tabIndex={-1} className="app-shell">
      <h1 tabIndex={-1} ref={heading}>{title}</h1>
      {message && <Alert tone="error" announce="urgent">{message}</Alert>}
      {session && current === 'Share' ? <SenderRoute key={session.id} onSessionEnd={() => {
        void restore().then(result => signedIn(result.session)).catch(() => signedIn());
      }} /> : <Panel>
        {!session
          ? <LoginForm initialDelay={delay} onLogin={(name, password) => login(name, password, signedIn)} />
          : session.temporary ? <>
            <ChangePasswordForm account={session.name} onChangePassword={changePassword} />
            <Button variant="tertiary" disabled={changing} onClick={signOut} pending={signingOut}>Sign out</Button>
          </> : <>
            <p>Signed in as <strong>{session.name}</strong>.</p>
            <p>This page is not available yet.</p>
          </>}
      </Panel>}
      {signingOut && <p role="status">Signing out…</p>}
    </main>
  </>;
}

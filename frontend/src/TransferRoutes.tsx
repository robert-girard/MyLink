import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { Alert } from './components/Alert';
import { Button } from './components/Button';
import { Navigation } from './components/Navigation';
import { SharePage, type Limits } from './components/SharePage';
import { ReceivePage } from './components/ReceivePage';
import { inspect, limits, uploader, type Access } from './transfers';

function ConnectionError() {
  return <>
    <Alert tone="error" announce="urgent">Could not reach MyLink.</Alert>
    <Button onClick={() => location.reload()}>Try again</Button>
  </>;
}

export function SenderRoute({ onSessionEnd }: { onSessionEnd: () => void }) {
  const [policy, setPolicy] = useState<Limits>();
  const [failed, setFailed] = useState(false);
  const recheck = useEffectEvent(onSessionEnd);
  useEffect(() => {
    let live = true;
    limits().then(value => {
      if (live) setPolicy(value);
    }).catch(() => {
      if (live) {
        setFailed(true);
        recheck();
      }
    });
    return () => { live = false; };
  }, []);
  if (failed) return <ConnectionError />;
  if (!policy) return <p role="status">Loading upload limits…</p>;
  return <SharePage limits={policy} onUpload={uploader(onSessionEnd)} share={navigator.share?.bind(navigator)} />;
}

export function RecipientRoute({ route }: { route: string }) {
  const [access, setAccess] = useState<Access>({ recipient: { state: 'loading' } });
  const [failed, setFailed] = useState(false);
  const version = useRef(0);
  const unlocking = useRef(false);

  async function load(password?: string) {
    const request = ++version.current;
    try {
      const result = await inspect(route, password);
      if (request !== version.current) return;
      setAccess(result);
      setFailed(false);
    } catch (error) {
      if (request !== version.current) return;
      if (password !== undefined) throw error;
      setFailed(true);
    }
  }

  const refresh = useEffectEvent(() => {
    if (!unlocking.current) void load();
  });

  useEffect(() => {
    document.title = 'Receive a file · MyLink';
    refresh();
    function visible() {
      if (!document.hidden) refresh();
    }
    document.addEventListener('visibilitychange', visible);
    window.addEventListener('focus', visible);
    return () => {
      ++version.current;
      document.removeEventListener('visibilitychange', visible);
      window.removeEventListener('focus', visible);
    };
  }, [route]);

  useEffect(() => {
    if (access.expiresAt === undefined) return;
    const deadline = access.expiresAt;
    let timer: number;
    function check() {
      const remaining = deadline - Date.now();
      if (remaining <= 0) setAccess({ recipient: { state: 'unavailable' } });
      else timer = window.setTimeout(check, Math.min(remaining, 2_147_483_647));
    }
    check();
    return () => clearTimeout(timer);
  }, [access.expiresAt]);

  return <>
    <Navigation />
    <main className="app-shell">
      <h1>Receive a file</h1>
      {failed ? <ConnectionError /> : <ReceivePage recipient={access.recipient} onUnlock={async password => {
        unlocking.current = true;
        try { await load(password); }
        finally { unlocking.current = false; }
      }} />}
    </main>
  </>;
}

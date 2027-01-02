import { formatGB } from './components/FileSummary';
import type { Limits, Progress, Upload } from './components/SharePage';
import type { Recipient } from './components/ReceivePage';

const mutation = { 'X-MyLink': '1' };
const json = { ...mutation, 'Content-Type': 'application/json' };

export async function limits(): Promise<Limits> {
  const response = await fetch('/api/uploads/limits');
  if (!response.ok) throw new Error('Could not load upload limits');
  return response.json();
}

function explain(key: string, maximum: number) {
  switch (key) {
    case 'global_slots': return `The installation has reached its limit of ${maximum} active share${maximum === 1 ? '' : 's'}.`;
    case 'sender_slots': return `You have reached your limit of ${maximum} active share${maximum === 1 ? '' : 's'}.`;
    case 'file_bytes': return `The file exceeds the ${formatGB(maximum)} file size limit.`;
    case 'total_bytes': return `The upload would exceed the ${formatGB(maximum)} storage limit.`;
    case 'lifetime_seconds': return `Select a lifetime of at most ${maximum} seconds.`;
    default: return 'Check the file and share details and try again.';
  }
}

function remove(path: string) {
  return fetch(path, { method: 'DELETE', headers: mutation, keepalive: true, signal: AbortSignal.timeout(10000) });
}

// XMLHttpRequest exposes browser upload progress and sends the File without a JS buffer.
function write(path: string, file: File, progress: (value: Progress) => void, signal: AbortSignal,
  stop: () => Promise<Response | undefined>) {
  const xhr = new XMLHttpRequest();
  function cancel() {
    // Let the DELETE compete with publication at the server. If the PUT already
    // committed, keep its response so the owner can remove the new share.
    void stop().then(response => { if (response?.status !== 404) xhr.abort(); });
  }
  return new Promise<XMLHttpRequest>((resolve, reject) => {
    xhr.open('PUT', path);
    xhr.setRequestHeader('X-MyLink', '1');
    xhr.responseType = 'json';
    const start = performance.now();
    xhr.upload.onprogress = ({ loaded }) => {
      const seconds = Math.ceil((performance.now() - start) / 1000 * (file.size - loaded) / loaded);
      const remaining = loaded === file.size ? 'Preparing link…'
        : loaded === 0 ? undefined : seconds <= 1 ? 'About 1 second remaining' : `About ${seconds} seconds remaining`;
      progress({ sent: loaded, remaining });
    };
    xhr.onload = () => resolve(xhr);
    xhr.onerror = xhr.onabort = () => reject(new Error('Upload stopped'));
    signal.addEventListener('abort', cancel, { once: true });
    xhr.send(file);
  }).finally(() => signal.removeEventListener('abort', cancel));
}

export function uploader(onSessionEnd: () => void): Upload {
  return async ({ file, ...metadata }, progress, signal) => {
    const response = await fetch('/api/uploads', {
      method: 'POST', headers: json,
      body: JSON.stringify({ ...metadata, file_name: file.name, bytes: file.size }),
    });
    if (response.status === 401 || response.status === 403) {
      onSessionEnd();
      throw new Error('Session ended');
    }
    if (response.status === 422) {
      const details = await response.json().catch(() => ({}));
      return { error: explain(details.limit, details.maximum) };
    }
    if (!response.ok) throw new Error('Reservation failed');
    const { upload_id } = await response.json();
    const path = '/api/uploads/' + upload_id;
    let cleanup: Promise<Response | undefined> | undefined;
    const stop = () => cleanup ??= remove(path).catch(() => undefined);
    const uncertain = { error: 'Could not confirm cancellation. Check your connection.' };
    let xhr: XMLHttpRequest;
    try {
      signal.throwIfAborted();
      xhr = await write(path, file, progress, signal, stop);
      if (xhr.status === 401 || xhr.status === 403) onSessionEnd();
      if (xhr.status !== 200 || !xhr.response) throw new Error('Publication failed');
    } catch (error) {
      const removed = await stop();
      if (signal.aborted && !removed?.ok) return uncertain;
      throw error;
    }
    const { route, share_id, expires_ms } = xhr.response;
    if (signal.aborted) {
      const removed = await remove('/api/shares/' + share_id).catch(() => undefined);
      if (!removed?.ok && removed?.status !== 404) return uncertain;
      throw signal.reason;
    }
    return { id: share_id, url: new URL(route, location.origin).href, expiresAt: expires_ms };
  };
}

export interface Access {
  recipient: Recipient;
  expiresAt?: number;
}

export async function inspect(route: string, password?: string): Promise<Access> {
  const response = await fetch('/api/receive' + route, password === undefined ? {} : {
    method: 'POST', headers: json, body: JSON.stringify({ password }),
  });
  if (response.status === 404) return { recipient: { state: 'unavailable' } };
  if (!response.ok && response.status !== 429) throw new Error('Link check failed');
  const data = await response.json();
  const now = Date.now();
  if (data.state === 'protected') {
    const deadline = data.deadline > data.now ? now + data.deadline - data.now : undefined;
    return { recipient: { state: 'protected', deadline } };
  }
  return { recipient: { state: 'ready', file: data.file }, expiresAt: now + data.expires_ms - data.now };
}

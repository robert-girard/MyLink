import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { test as base } from '@playwright/test';

interface Server {
  url: string;
  advance(ms: number): Promise<number>;
}

export const test = base.extend<{ server: Server }>({
  server: async ({}, use) => {
    const child = spawn(process.env.MYLINK_E2E_SERVER!, [], {
      cwd: '../backend', stdio: ['pipe', 'pipe', 'inherit'],
    });
    const exited = once(child, 'close');
    const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
    async function readLine() {
      let line = await lines.next();
      // Operational JSON shares stdout with the test clock protocol.
      while (!line.done && line.value.startsWith('{')) line = await lines.next();
      if (line.done) throw new Error('MyLink test server stopped unexpectedly');
      return line.value;
    }

    try {
      await use({
        url: await readLine(),
        async advance(ms) {
          if (!Number.isSafeInteger(ms) || ms < 0) throw new Error('Expected nonnegative milliseconds');
          child.stdin.write(ms + '\n');
          return Number(await readLine());
        },
      });
    } finally {
      child.stdin.end();
      const [code] = await exited;
      if (code !== 0) throw new Error(`MyLink test server exited with code ${code}`);
    }
  },
  baseURL: async ({ server }, use) => use(server.url),
});

export { expect } from '@playwright/test';

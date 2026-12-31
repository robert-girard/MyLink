import { execFileSync } from 'node:child_process';

// Build once before workers start, including on a clean checkout.
export default function build() {
  execFileSync('npm', ['run', 'build'], { stdio: 'inherit' });
  const output = execFileSync('cargo', [
    'build', '--locked', '--example', 'e2e', '--message-format=json-render-diagnostics',
  ], { cwd: '../backend', encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

  // Respect Cargo's configured target directory and platform executable suffix.
  for (const line of output.trim().split('\n')) {
    const artifact = JSON.parse(line);
    if (artifact.target?.name === 'e2e' && artifact.executable) {
      process.env.MYLINK_E2E_SERVER = artifact.executable;
      return;
    }
  }
  throw new Error('Cargo did not produce the MyLink test server');
}

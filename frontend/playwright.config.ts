import { defineConfig, devices } from '@playwright/test';

const viewports = [
  { name: 'small-phone', width: 320, height: 568 },
  { name: 'phone', width: 390, height: 844 },
  { name: 'tablet', width: 768, height: 1024 },
  { name: 'desktop', width: 1280, height: 720 },
  { name: 'wide-desktop', width: 1920, height: 1080 },
];

export default defineConfig({
  testDir: './tests/e2e',
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 2 : 0,
  reporter: process.env.CI ? 'github' : 'list',
  use: {
    baseURL: 'http://127.0.0.1:5173',
    trace: 'retain-on-failure',
  },
  projects: [
    ...viewports.map((viewport) => ({
      name: `chromium-${viewport.name}`,
      use: { ...devices['Desktop Chrome'], viewport },
    })),
    ...viewports.map((viewport) => ({
      name: `firefox-${viewport.name}`,
      use: { ...devices['Desktop Firefox'], viewport },
    })),
    ...viewports.map((viewport) => ({
      name: `webkit-${viewport.name}`,
      use: { ...devices['Desktop Safari'], viewport },
    })),
  ],
  webServer: {
    command: 'npm run dev -- --host 127.0.0.1',
    url: 'http://127.0.0.1:5173',
    reuseExistingServer: !process.env.CI,
    timeout: 30_000,
  },
});

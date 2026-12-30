import { defineConfig, devices } from '@playwright/test';

const isCi = !!process.env['CI'];

// On the computer of whoever programs, the Chrome that is already there. The CI has the three engines
// that Playwright brings: WebKit is the one of Safari.
const engines = {
  chromium: devices['Desktop Chrome'],
  firefox: devices['Desktop Firefox'],
  webkit: devices['Desktop Safari'],
};
const viewport = { width: 1440, height: 900 };

export default defineConfig({
  testDir: '.',
  // What is downloaded has its own test, that the workflow of the versions runs.
  [process.env['CRAWLROAD_PACKAGE'] ? 'testMatch' : 'testIgnore']: 'package.spec.ts',
  outputDir: '../dist-e2e/results',
  globalSetup: './setup.ts',
  fullyParallel: true,
  forbidOnly: isCi,
  // A test that fails now and then is a fault: it is found, and not tried again until it passes.
  retries: 0,
  timeout: 60_000,
  expect: { timeout: 10_000 },
  reporter: [['list'], ['html', { open: 'never', outputFolder: '../dist-e2e/report' }]],
  use: { locale: 'en-GB', trace: 'retain-on-failure' },
  projects: isCi
    ? Object.entries(engines).map(([name, use]) => ({ name, use: { ...use, viewport } }))
    : [{ name: 'chrome', use: { ...engines.chromium, viewport, channel: 'chrome' } }],
});

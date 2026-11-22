import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: './tests', testMatch: '**/*.spec.ts', workers: 1, fullyParallel: false,
  timeout: 30000, reporter: 'list', outputDir: '/workspace/browser-results',
  use: {baseURL: 'http://127.0.0.1:4173', browserName: 'chromium', headless: true, screenshot: 'only-on-failure'},
  webServer: {command: 'node tests/test-server.mjs', url: 'http://127.0.0.1:4173', reuseExistingServer: false},
});

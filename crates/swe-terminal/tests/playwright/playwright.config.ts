import { defineConfig, devices } from '@playwright/test';

/**
 * Playwright configuration for swe-terminal integration tests
 *
 * These tests verify the terminal service functionality by:
 * 1. Starting a test harness server that exposes the Rust terminal API over HTTP
 * 2. Running E2E tests that interact with the API
 * 3. Validating terminal behavior (session management, I/O, events, etc.)
 */
export default defineConfig({
  testDir: './tests',

  // Test execution settings
  fullyParallel: false, // Terminal tests should run sequentially to avoid port conflicts
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: 1, // Single worker to avoid conflicts

  // Timeouts
  timeout: 30000, // 30s per test
  expect: {
    timeout: 5000, // 5s for assertions
  },

  // Reporting
  reporter: [
    ['html', { outputFolder: 'playwright-report' }],
    ['json', { outputFile: 'test-results/results.json' }],
    ['list'],
  ],

  use: {
    // Base URL for test harness API
    baseURL: 'http://localhost:3000',

    // Tracing
    trace: 'on-first-retry',

    // Screenshots
    screenshot: 'only-on-failure',

    // Video
    video: 'retain-on-failure',
  },

  projects: [
    {
      name: 'terminal-integration',
      testMatch: '**/*.spec.ts',
    },
  ],

  // Test harness server
  webServer: {
    command: 'cargo run --manifest-path test-harness/Cargo.toml',
    url: 'http://localhost:3000/health',
    reuseExistingServer: !process.env.CI,
    timeout: 120000, // 2 minutes for Rust compilation
    stdout: 'pipe',
    stderr: 'pipe',
  },
});

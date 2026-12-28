import { existsSync } from 'node:fs'
import { defineConfig, devices } from '@playwright/test'
import { ACCOUNTS_FILE } from './src/accounts'

if (existsSync(ACCOUNTS_FILE)) process.loadEnvFile(ACCOUNTS_FILE)

export default defineConfig({
  testDir: './tests',
  fullyParallel: true,
  workers: 3,
  timeout: 90_000,
  expect: { timeout: 15_000 },
  forbidOnly: Boolean(process.env.CI),
  reporter: [['list'], ['html', { open: 'never' }]],
  use: {
    ...devices['Desktop Chrome'],
    channel: 'chrome',
    locale: 'id-ID',
    timezoneId: 'Asia/Jakarta',
    actionTimeout: 15_000,
    navigationTimeout: 30_000,
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'accounts', testMatch: 'setup/accounts.ts' },
    { name: 'sessions', testMatch: 'setup/sessions.ts' },
    {
      name: 'school',
      testMatch: 'setup/school.ts',
      dependencies: ['sessions'],
    },
    { name: 'pages', testMatch: '**/*.spec.ts', dependencies: ['school'] },
  ],
})

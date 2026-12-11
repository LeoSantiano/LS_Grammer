import { defineConfig } from '@playwright/test';

// Loads the built extension (dist/) into Chromium. Run `pnpm build` first.
export default defineConfig({
  testDir: './tests',
  timeout: 60_000,
  workers: 1,
  use: { trace: 'off' },
});

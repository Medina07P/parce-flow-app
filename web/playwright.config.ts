import { defineConfig, devices } from '@playwright/test';

// La API y la base las levanta quien corre la prueba (ver README).
export default defineConfig({
  testDir: 'e2e',
  use: {
    ...devices['Pixel 7'],
    baseURL: process.env.E2E_URL || 'http://localhost:5173',
    // En local sirve el Chrome instalado; en CI, el Chromium de Playwright.
    channel: process.env.CI ? undefined : 'chrome',
    trace: 'retain-on-failure',
    // Sin desplazamiento animado, los toques no persiguen un blanco que se mueve.
    contextOptions: { reducedMotion: 'reduce' },
  },
  webServer: process.env.E2E_URL
    ? undefined
    : { command: 'npm run dev', url: 'http://localhost:5173', reuseExistingServer: true },
});

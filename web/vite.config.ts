import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { loadEnv, type Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

/** La lista de archivos que el service worker guarda (spec 07e). */
const precache = (): Plugin => ({
  name: 'precache',
  apply: 'build',
  generateBundle(_, archivos) {
    const lista = Object.keys(archivos)
      .filter((nombre) => nombre.startsWith('assets/') && !nombre.endsWith('.map'))
      .map((nombre) => `/${nombre}`);
    this.emitFile({
      type: 'asset',
      fileName: 'precache.json',
      source: JSON.stringify(['/', ...lista]),
    });
  },
});

export default defineConfig(({ mode }) => ({
  plugins: [react(), tailwindcss(), precache()],
  server: { proxy: { '/v1': loadEnv(mode, '.', '').API_URL || 'http://localhost:8080' } },
  test: {
    environment: 'jsdom',
    setupFiles: './src/pruebas/preparar.ts',
    include: ['src/**/*.test.{ts,tsx}', 'worker/**/*.test.ts'],
  },
}));

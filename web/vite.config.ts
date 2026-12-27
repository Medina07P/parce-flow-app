import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { loadEnv } from 'vite';
import { defineConfig } from 'vitest/config';

export default defineConfig(({ mode }) => ({
  plugins: [react(), tailwindcss()],
  server: { proxy: { '/v1': loadEnv(mode, '.', '').API_URL || 'http://localhost:8080' } },
  test: {
    environment: 'jsdom',
    setupFiles: './src/pruebas/preparar.ts',
    include: ['src/**/*.test.{ts,tsx}', 'worker/**/*.test.ts'],
  },
}));

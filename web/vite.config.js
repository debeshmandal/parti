import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
  server: {
    headers: {
      'Cross-Origin-Opener-Policy':   'same-origin',
      'Cross-Origin-Embedder-Policy': 'require-corp',
    },
    fs: {
      allow: ['..'],  // allow serving files from the repo root (includes ../pkg)
    },
  },
  optimizeDeps: {
    exclude: ['parti-physics'],
  },
  build: {
    target: 'esnext',
  },
  resolve: {
    alias: {
      'parti-physics': path.resolve(__dirname, '../pkg/parti_physics.js'),
    },
  },
});

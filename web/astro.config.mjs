// @ts-check
import { defineConfig } from 'astro/config';

// Gyroxide backend for `npm run dev` (METRICS_PORT, or the Docker host port).
const backend = process.env.GYROXIDE_URL || 'http://localhost:49152';

export default defineConfig({
  output: 'static',
  trailingSlash: 'ignore',
  build: { format: 'directory' },
  devToolbar: { enabled: false },
  redirects: { '/': '/admin' },
  vite: {
    server: {
      proxy: {
        '/api': backend,
        '/admin/login': backend,
        '/admin/logout': backend,
      },
    },
  },
});

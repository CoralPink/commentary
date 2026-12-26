import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { ENABLE_UUID_FALLBACK: true },
  resolve: {
    alias: [
      {
        find: /^@\/search\/search_core\.js$/,
        replacement: fileURLToPath(new URL('./test/mocks/search_core.ts', import.meta.url)),
      },
      {
        find: /^@\//,
        replacement: fileURLToPath(new URL('./', import.meta.url)),
      },
    ],
  },
  test: {
    environment: 'happy-dom',
    pool: 'vmThreads',
    environmentOptions: {
      happyDOM: {
        settings: {
          handleDisabledFileLoadingAsSuccess: true,
        },
      },
    },
    include: ['test/**/*.test.ts'],
  },
});

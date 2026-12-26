import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

const aliases = (wasmModule: string) => [
  {
    find: /^@\/search\/search_core\.js$/,
    replacement: fileURLToPath(new URL(wasmModule, import.meta.url)),
  },
  {
    find: /^@\//,
    replacement: fileURLToPath(new URL('./', import.meta.url)),
  },
];

export default defineConfig({
  test: {
    coverage: { exclude: ['test/**'] },
    projects: [
      {
        define: { ENABLE_UUID_FALLBACK: true },
        resolve: { alias: aliases('./test/mocks/search_core.ts') },
        test: {
          name: 'unit',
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
          exclude: ['test/integration/**'],
        },
      },
      {
        resolve: { alias: aliases('../rs/wasm/pkg/search_core.js') },
        test: {
          name: 'integration',
          environment: 'node',
          pool: 'threads',
          include: ['test/integration/**/*.test.ts'],
        },
      },
    ],
  },
});

import { afterEach, expect, it, vi } from 'vitest';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

it('generates a v4 UUID when the LAN dev server lacks randomUUID', async () => {
  vi.stubGlobal('crypto', { getRandomValues: (bytes: Uint8Array) => bytes.fill(0xff) });
  const { getUUID } = await import('@/utils/random.ts');

  expect(getUUID()).toBe('ffffffff-ffff-4fff-bfff-ffffffffffff');
});

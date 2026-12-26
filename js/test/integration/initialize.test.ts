import { afterEach, expect, it, vi } from 'vitest';
import { wasmResponse } from './wasm.ts';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

it('shares one Wasm load across concurrent and subsequent calls', async () => {
  const fetchWasm = vi.fn(wasmResponse);
  vi.stubGlobal('fetch', fetchWasm);
  const { default: init } = await import('@/search/search_core.js');

  const [first, second] = await Promise.all([init(), init()]);
  expect(first.memory).toBeInstanceOf(WebAssembly.Memory);
  expect(second).toBe(first);
  expect(await init()).toBe(first);
  expect(fetchWasm).toHaveBeenCalledOnce();
});

it('allows a fresh attempt after a shared load fails', async () => {
  const fetchWasm = vi.fn(async () => wasmResponse()).mockRejectedValueOnce(new Error('offline'));
  vi.stubGlobal('fetch', fetchWasm);
  const { default: init } = await import('@/search/search_core.js');

  await Promise.all([expect(init()).rejects.toThrow('offline'), expect(init()).rejects.toThrow('offline')]);
  expect(fetchWasm).toHaveBeenCalledOnce();

  const retry = await init();
  expect(retry.memory).toBeInstanceOf(WebAssembly.Memory);
  expect(await init()).toBe(retry);
  expect(fetchWasm).toHaveBeenCalledTimes(2);
});

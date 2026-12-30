import { assert, expect, it, vi } from 'vitest';
import { decodeSearchResult } from '@/search/decode.ts';
import type { SearchWorkerRequest, SearchWorkerResponse } from '@/search/worker/protocol.ts';
import type { UUID } from '@/utils/random.ts';
import { wasmResponse } from './wasm.ts';

it('loads the index and transfers a decodable search result through the worker protocol', async ({
  onTestFinished,
}) => {
  const { port1: client, port2: worker } = new MessageChannel();
  onTestFinished(() => {
    client.close();
    worker.close();
    vi.unstubAllGlobals();
  });

  vi.stubGlobal('self', worker);
  vi.stubGlobal('fetch', wasmResponse);
  await import('@/search/worker/entry.ts');
  worker.start();
  const { Finder } = await import('@/search/search_core.js');
  const search = vi.spyOn(Finder.prototype, 'search');
  onTestFinished(() => search.mockRestore());

  const send = (request: SearchWorkerRequest) =>
    new Promise<SearchWorkerResponse>(resolve => {
      client.onmessage = ({ data }) => resolve(data);
      client.postMessage(request);
    });

  const id = crypto.randomUUID() as UUID;
  const ready = await send({
    type: 'initialize-search',
    id,
    rootPath: '/',
    docUrls: ['guide.html'],
    docs: { '0': { id: '0', body: 'Rust 入門', breadcrumbs: 'Guide' } },
  });
  expect(ready).toEqual({ type: 'ready', id });

  const searchId = crypto.randomUUID() as UUID;
  const response = await send({ type: 'search', id: searchId, query: 'Rust' });
  assert(response.type === 'search-result');
  expect(response.id).toBe(searchId);
  expect(decodeSearchResult(response.result).html).toContain('<mark>Rust</mark> 入門');

  // Transferring the original result detaches its buffer on the worker side.
  expect(search.mock.results[0]?.value.buffer.byteLength).toBe(0);

  const next = await send({ type: 'search', id: crypto.randomUUID() as UUID, query: '入門' });
  assert(next.type === 'search-result');
  expect(decodeSearchResult(next.result).html).toContain('Rust <mark>入門</mark>');
});

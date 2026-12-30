import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as protocol from '@/search/worker/protocol.ts';
import { getUUID } from '@/utils/random.ts';

const wasm = vi.hoisted(() => ({
  init: vi.fn<() => Promise<unknown>>(),
  search: vi.fn<(query: string) => Uint8Array>(),
  finder: vi.fn(),
  match: vi.fn(),
}));

vi.mock('@/search/search_core.js', () => ({
  default: wasm.init,
  Finder: class {
    constructor(rootPath: string, docUrls: string[], docs: Record<string, unknown>) {
      wasm.finder(rootPath, docUrls, docs);
    }

    search(query: string): Uint8Array {
      return wasm.search(query);
    }
  },
  get_match_sentences: wasm.match,
}));

describe('search worker', () => {
  let receive: (event: MessageEvent<protocol.SearchWorkerRequest>) => void;
  const postMessage = vi.fn();

  beforeEach(async () => {
    vi.resetModules();
    wasm.init.mockReset().mockResolvedValue(undefined);
    wasm.search.mockReset();
    wasm.finder.mockReset();
    wasm.match.mockReset();
    postMessage.mockReset();
    vi.stubGlobal('self', {
      addEventListener: (type: string, listener: typeof receive) => {
        if (type === 'message') receive = listener;
      },
      postMessage,
    });
    await import('@/search/worker/entry.ts');
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  const send = (request: protocol.SearchWorkerRequest): void => {
    receive(new MessageEvent('message', { data: request }));
  };

  it('waits for WASM initialization before matching and loading the index concurrently', async () => {
    const matchId = getUUID();
    const initId = getUUID();
    let finishInit!: () => void;
    wasm.init.mockReturnValue(
      new Promise<void>(resolve => {
        finishInit = resolve;
      }),
    );
    const match = { index: [{ start: 1, end: 3 }], hadMatch: true };
    wasm.match.mockReturnValue(match);

    send({ id: matchId, type: protocol.REQUEST_TYPE_MATCH, term: 'bc', text: 'abcd' });
    send({ id: initId, type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH, rootPath: '/', docUrls: ['/page'], docs: {} });
    expect(wasm.init).toHaveBeenCalledTimes(2);
    expect(wasm.match).not.toHaveBeenCalled();
    expect(wasm.finder).not.toHaveBeenCalled();
    expect(postMessage).not.toHaveBeenCalled();

    finishInit();
    await vi.waitFor(() => expect(postMessage).toHaveBeenCalledTimes(2));
    expect(wasm.match).toHaveBeenCalledWith('bc', 'abcd');
    expect(wasm.finder).toHaveBeenCalledWith('/', ['/page'], {});
    expect(postMessage).toHaveBeenCalledWith({ type: protocol.RESPONSE_TYPE_MARK_RESULT, id: matchId, result: match });
    expect(postMessage).toHaveBeenCalledWith({ type: protocol.RESPONSE_TYPE_READY, id: initId });
  });

  it('transfers the original search result buffer', async () => {
    const bytes = new Uint8Array([1, 2]);
    const searchId = getUUID();
    send({ id: getUUID(), type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH, rootPath: '/', docUrls: [], docs: {} });
    await vi.waitFor(() => expect(postMessage).toHaveBeenCalledOnce());
    postMessage.mockClear();
    wasm.search.mockReturnValue(bytes);

    send({ id: searchId, type: protocol.REQUEST_TYPE_SEARCH, query: 'query' });
    expect(wasm.search).toHaveBeenCalledWith('query');
    const [response, transfer] = postMessage.mock.calls[0]!;
    expect(response).toMatchObject({ type: protocol.RESPONSE_TYPE_SEARCH_RESULT, id: searchId });
    expect([...new Uint8Array(response.result)]).toEqual([1, 2]);
    expect(transfer[0]).toBe(response.result);
    expect(response.result).toBe(bytes.buffer);
  });

  it('reports searches before the index is loaded', () => {
    const searchId = getUUID();
    send({ id: searchId, type: protocol.REQUEST_TYPE_SEARCH, query: 'query' });
    expect(postMessage).toHaveBeenCalledWith({
      type: protocol.RESPONSE_TYPE_ERROR,
      id: searchId,
      error: 'Error: Search worker has not loaded its index',
    });
  });

  it('retries WASM initialization after a failure', async () => {
    const firstId = getUUID();
    const retryId = getUUID();
    wasm.init.mockRejectedValueOnce(new Error('load failed'));
    wasm.match.mockReturnValue({ index: [], hadMatch: false });
    send({ id: firstId, type: protocol.REQUEST_TYPE_MATCH, term: 'a', text: 'b' });
    await vi.waitFor(() =>
      expect(postMessage).toHaveBeenCalledWith({
        type: protocol.RESPONSE_TYPE_ERROR,
        id: firstId,
        error: 'Error: load failed',
      }),
    );
    send({ id: retryId, type: protocol.REQUEST_TYPE_MATCH, term: 'a', text: 'b' });
    await vi.waitFor(() =>
      expect(postMessage).toHaveBeenCalledWith({
        type: protocol.RESPONSE_TYPE_MARK_RESULT,
        id: retryId,
        result: { index: [], hadMatch: false },
      }),
    );
    expect(wasm.init).toHaveBeenCalledTimes(2);
  });
});

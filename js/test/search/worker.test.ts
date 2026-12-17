import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as protocol from '@/search/worker/protocol.ts';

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

  it('shares WASM initialization between concurrent matching and index loading', async () => {
    let finishInit!: () => void;
    wasm.init.mockReturnValue(
      new Promise<void>(resolve => {
        finishInit = resolve;
      }),
    );
    const match = { index: [{ start: 1, end: 3 }], hadMatch: true };
    wasm.match.mockReturnValue(match);

    send({ id: 1, type: protocol.REQUEST_TYPE_MATCH, term: 'bc', text: 'abcd' });
    send({ id: 2, type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH, rootPath: '/', docUrls: ['/page'], docs: {} });
    expect(wasm.init).toHaveBeenCalledOnce();
    expect(postMessage).not.toHaveBeenCalled();

    finishInit();
    await vi.waitFor(() => expect(postMessage).toHaveBeenCalledTimes(2));
    expect(wasm.match).toHaveBeenCalledWith('bc', 'abcd');
    expect(wasm.finder).toHaveBeenCalledWith('/', ['/page'], {});
    expect(postMessage).toHaveBeenCalledWith({ type: protocol.RESPONSE_TYPE_MARK_RESULT, id: 1, result: match });
    expect(postMessage).toHaveBeenCalledWith({ type: protocol.RESPONSE_TYPE_READY, id: 2 });
  });

  it('returns search bytes in a transferable buffer', async () => {
    send({ id: 1, type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH, rootPath: '/', docUrls: [], docs: {} });
    await vi.waitFor(() => expect(postMessage).toHaveBeenCalledOnce());
    postMessage.mockClear();
    const bytes = new Uint8Array([9, 1, 2, 8]).subarray(1, 3);
    wasm.search.mockReturnValue(bytes);

    send({ id: 2, type: protocol.REQUEST_TYPE_SEARCH, query: 'query' });
    expect(wasm.search).toHaveBeenCalledWith('query');
    const [response, transfer] = postMessage.mock.calls[0]!;
    expect(response).toMatchObject({ type: protocol.RESPONSE_TYPE_SEARCH_RESULT, id: 2 });
    expect([...new Uint8Array(response.result)]).toEqual([1, 2]);
    expect(transfer).toEqual([response.result]);
  });

  it('reports searches before the index is loaded', () => {
    send({ id: 3, type: protocol.REQUEST_TYPE_SEARCH, query: 'query' });
    expect(postMessage).toHaveBeenCalledWith({
      type: protocol.RESPONSE_TYPE_ERROR,
      id: 3,
      error: 'Error: Search worker has not loaded its index',
    });
  });

  it('retries WASM initialization after a failure', async () => {
    wasm.init.mockRejectedValueOnce(new Error('load failed'));
    wasm.match.mockReturnValue({ index: [], hadMatch: false });
    send({ id: 1, type: protocol.REQUEST_TYPE_MATCH, term: 'a', text: 'b' });
    await vi.waitFor(() =>
      expect(postMessage).toHaveBeenCalledWith({
        type: protocol.RESPONSE_TYPE_ERROR,
        id: 1,
        error: 'Error: load failed',
      }),
    );
    send({ id: 2, type: protocol.REQUEST_TYPE_MATCH, term: 'a', text: 'b' });
    await vi.waitFor(() =>
      expect(postMessage).toHaveBeenCalledWith({
        type: protocol.RESPONSE_TYPE_MARK_RESULT,
        id: 2,
        result: { index: [], hadMatch: false },
      }),
    );
    expect(wasm.init).toHaveBeenCalledTimes(2);
  });
});

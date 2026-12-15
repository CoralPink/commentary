import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as protocol from '@/search/worker/protocol.ts';

class TestWorker {
  static instances: TestWorker[] = [];
  readonly postMessage = vi.fn<(request: protocol.SearchWorkerRequest) => void>();
  readonly terminate = vi.fn();
  readonly url: string;
  readonly options: WorkerOptions;
  private onMessage?: (event: MessageEvent<protocol.SearchWorkerResponse>) => void;
  private onError?: (event: { message: string }) => void;

  constructor(url: string, options: WorkerOptions) {
    this.url = url;
    this.options = options;
    TestWorker.instances.push(this);
  }

  addEventListener(type: string, listener: (event: never) => void): void {
    if (type === 'message') {
      this.onMessage = listener as (event: MessageEvent<protocol.SearchWorkerResponse>) => void;
    } else if (type === 'error') {
      this.onError = listener as (event: { message: string }) => void;
    }
  }

  respond(response: protocol.SearchWorkerResponse): void {
    this.onMessage?.(new MessageEvent('message', { data: response }));
  }

  fail(message: string): void {
    this.onError?.({ message });
  }

  request(index: number): protocol.SearchWorkerRequest {
    const request = this.postMessage.mock.calls[index]?.[0];
    if (!request) {
      throw new Error(`Missing request ${index}`);
    }
    return request;
  }
}

describe('search worker client', () => {
  let client: typeof import('@/search/worker/client.ts');

  beforeEach(async () => {
    vi.resetModules();
    TestWorker.instances = [];
    vi.stubGlobal('Worker', TestWorker);
    client = await import('@/search/worker/client.ts');
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('initializes once and sends searches after the index is ready', async () => {
    expect(TestWorker.instances).toHaveLength(0);
    await expect(client.searchInWorker('early')).rejects.toThrow('Search worker has not loaded its index');

    const ready = client.initializeSearch('/', ['/page'], { '0': { title: 'Page' } });
    const alsoReady = client.initializeSearch('/', ['/page'], {});
    const search = client.searchInWorker('query');
    const worker = TestWorker.instances[0]!;

    expect(TestWorker.instances).toHaveLength(1);
    expect(worker.options).toEqual({ type: 'module' });
    expect(worker.postMessage).toHaveBeenCalledOnce();
    const init = worker.request(0);
    expect(init).toMatchObject({ type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH, rootPath: '/', docUrls: ['/page'], docs: { '0': { title: 'Page' } } });
    worker.respond({ type: protocol.RESPONSE_TYPE_READY, id: init.id });
    await Promise.all([ready, alsoReady]);
    await vi.waitFor(() => expect(worker.postMessage).toHaveBeenCalledTimes(2));
    const request = worker.request(1);
    expect(request).toMatchObject({ type: protocol.REQUEST_TYPE_SEARCH, query: 'query' });
    const result = new Uint8Array([1, 2, 3]).buffer;
    worker.respond({ type: protocol.RESPONSE_TYPE_SEARCH_RESULT, id: request.id, result });
    await expect(search).resolves.toBe(result);
  });

  it('matches responses to requests even when they arrive out of order', async () => {
    const first = client.matchInWorker('first', 'one');
    const second = client.matchInWorker('second', 'two');
    const worker = TestWorker.instances[0]!;
    const firstRequest = worker.request(0);
    const secondRequest = worker.request(1);
    expect(firstRequest).toMatchObject({ type: protocol.REQUEST_TYPE_MATCH, term: 'first', text: 'one' });
    expect(secondRequest).toMatchObject({ type: protocol.REQUEST_TYPE_MATCH, term: 'second', text: 'two' });
    const firstResult = { index: [{ start: 0, end: 1 }], hadMatch: true };
    const secondResult = { index: [], hadMatch: false };
    worker.respond({ type: protocol.RESPONSE_TYPE_MARK_RESULT, id: secondRequest.id, result: secondResult });
    worker.respond({ type: protocol.RESPONSE_TYPE_MARK_RESULT, id: firstRequest.id, result: firstResult });
    await expect(first).resolves.toEqual(firstResult);
    await expect(second).resolves.toEqual(secondResult);
  });

  it('rejects pending requests and creates a new worker after a worker error', async () => {
    const pending = client.matchInWorker('a', 'a');
    const rejected = expect(pending).rejects.toThrow('worker crashed');
    const worker = TestWorker.instances[0]!;
    worker.fail('worker crashed');
    await rejected;
    expect(worker.terminate).toHaveBeenCalledOnce();

    const retry = client.matchInWorker('b', 'b');
    const replacement = TestWorker.instances[1]!;
    replacement.respond({ type: protocol.RESPONSE_TYPE_MARK_RESULT, id: replacement.request(0).id, result: { index: [], hadMatch: false } });
    await expect(retry).resolves.toEqual({ index: [], hadMatch: false });
  });

  it('allows initialization to be retried after a worker response error', async () => {
    const ready = client.initializeSearch('/', [], {});
    const rejected = expect(ready).rejects.toThrow('invalid index');
    const worker = TestWorker.instances[0]!;
    worker.respond({ type: protocol.RESPONSE_TYPE_ERROR, id: worker.request(0).id, error: 'invalid index' });
    await rejected;

    const retry = client.initializeSearch('/', [], {});
    worker.respond({ type: protocol.RESPONSE_TYPE_READY, id: worker.request(1).id });
    await expect(retry).resolves.toBeUndefined();
    expect(TestWorker.instances).toHaveLength(1);
  });
});

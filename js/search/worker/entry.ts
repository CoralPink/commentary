import initWasm, { Finder, get_match_sentences } from '@/search/search_core.js';
import * as protocol from './protocol.ts';

let wasmPromise: Promise<void> | null = null;
let finder: Finder | null = null;

const ensureWasm = (): Promise<void> => {
  if (wasmPromise === null) {
    wasmPromise = initWasm()
      .then(() => undefined)
      .catch((error: unknown) => {
        wasmPromise = null;
        throw error;
      });
  }

  return wasmPromise;
};

self.addEventListener('message', (event: MessageEvent<protocol.SearchWorkerRequest>): void => {
  const request = event.data;

  void (async (): Promise<void> => {
    try {
      switch (request.type) {
        case protocol.REQUEST_TYPE_INITIALIZE_SEARCH:
          await ensureWasm();

          finder = new Finder(request.rootPath, request.docUrls, request.docs);
          self.postMessage({
            type: protocol.RESPONSE_TYPE_READY,
            id: request.id,
          } satisfies protocol.SearchWorkerResponse);

          break;

        case protocol.REQUEST_TYPE_SEARCH: {
          if (finder === null) {
            throw new Error('Search worker has not loaded its index');
          }

          const result = finder.search(request.query);
          const buffer = new ArrayBuffer(result.byteLength);

          new Uint8Array(buffer).set(result);

          self.postMessage(
            {
              type: protocol.RESPONSE_TYPE_SEARCH_RESULT,
              id: request.id,
              result: buffer,
            } satisfies protocol.SearchWorkerResponse,
            [buffer],
          );

          break;
        }

        case protocol.REQUEST_TYPE_MATCH:
          await ensureWasm();

          self.postMessage({
            type: protocol.RESPONSE_TYPE_MARK_RESULT,
            id: request.id,
            result: get_match_sentences(request.term, request.text),
          } satisfies protocol.SearchWorkerResponse);

          break;
      }
    } catch (error: unknown) {
      self.postMessage({
        type: protocol.RESPONSE_TYPE_ERROR,
        id: request.id,
        error: String(error),
      } satisfies protocol.SearchWorkerResponse);
    }
  })();
});

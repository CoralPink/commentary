import initWasm, { Finder, get_match_sentences } from '@/search/search_core.js';
import * as protocol from './protocol.ts';

let finder: Finder | null = null;

self.addEventListener('message', (event: MessageEvent<protocol.SearchWorkerRequest>): void => {
  const request = event.data;

  void (async (): Promise<void> => {
    try {
      switch (request.type) {
        case protocol.REQUEST_TYPE_INITIALIZE_SEARCH:
          await initWasm();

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

          // Integration tests verify that wasm-bindgen returns an owned, full-buffer view.
          const payload = finder.search(request.query).buffer as ArrayBuffer;

          self.postMessage(
            {
              type: protocol.RESPONSE_TYPE_SEARCH_RESULT,
              id: request.id,
              result: payload,
            } satisfies protocol.SearchWorkerResponse,
            [payload],
          );

          break;
        }

        case protocol.REQUEST_TYPE_MATCH:
          await initWasm();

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

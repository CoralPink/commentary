import initWasm, { Finder, get_match_sentences } from './search_core.js';
import {
  REQUEST_TYPE_INITIALIZE_SEARCH,
  REQUEST_TYPE_INITIALIZE_WASM,
  REQUEST_TYPE_MATCH,
  REQUEST_TYPE_SEARCH,
} from './searchWorkerProtocol.ts';

type InitializeWasmRequest = { id: number; type: typeof REQUEST_TYPE_INITIALIZE_WASM };
type InitializeSearchRequest = {
  id: number;
  type: typeof REQUEST_TYPE_INITIALIZE_SEARCH;
  rootPath: string;
  docUrls: string[];
  docs: Record<string, unknown>;
};
type SearchRequest = { id: number; type: typeof REQUEST_TYPE_SEARCH; query: string };
type MatchRequest = { id: number; type: typeof REQUEST_TYPE_MATCH; term: string; text: string };
type WorkerRequest = InitializeWasmRequest | InitializeSearchRequest | SearchRequest | MatchRequest;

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

self.addEventListener('message', (event: MessageEvent<WorkerRequest>): void => {
  const request = event.data;

  void (async (): Promise<void> => {
    try {
      switch (request.type) {
        case REQUEST_TYPE_INITIALIZE_WASM:
          await ensureWasm();
          self.postMessage({ type: 'ready', id: request.id });
          break;

        case REQUEST_TYPE_INITIALIZE_SEARCH:
          await ensureWasm();
          finder = new Finder(request.rootPath, request.docUrls, request.docs);
          self.postMessage({ type: 'ready', id: request.id });
          break;

        case REQUEST_TYPE_SEARCH: {
          if (finder === null) {
            throw new Error('Search worker has not loaded its index');
          }

          const result = finder.search(request.query);
          const buffer = result.buffer.slice(result.byteOffset, result.byteOffset + result.byteLength);
          self.postMessage({ type: 'search-result', id: request.id, result: buffer }, [buffer]);
          break;
        }

        case REQUEST_TYPE_MATCH:
          await ensureWasm();
          self.postMessage({
            type: 'mark-result',
            id: request.id,
            result: get_match_sentences(request.term, request.text),
          });
          break;
      }
    } catch (error: unknown) {
      self.postMessage({ type: 'error', id: request.id, error: String(error) });
    }
  })();
});

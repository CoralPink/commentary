import { ROOT_PATH } from '@/constants.ts';
import type { UUID } from '@/utils/random.ts';
import { createUUIDSequence } from '@/utils/sequence.ts';
import * as protocol from './protocol.ts';

type PendingRequest = {
  resolve: (response: protocol.SearchWorkerResponse) => void;
  reject: (error: Error) => void;
};

type ReadyResponse = Extract<protocol.SearchWorkerResponse, { type: typeof protocol.RESPONSE_TYPE_READY }>;
type SearchResultResponse = Extract<
  protocol.SearchWorkerResponse,
  { type: typeof protocol.RESPONSE_TYPE_SEARCH_RESULT }
>;
type MarkResultResponse = Extract<protocol.SearchWorkerResponse, { type: typeof protocol.RESPONSE_TYPE_MARK_RESULT }>;
type SearchIndex = { rootPath: string; docUrls: string[]; docs: Record<string, unknown> };

const requestSequence = createUUIDSequence();
const pendingRequests = new Map<UUID, PendingRequest>();

let worker: Worker | null = null;
let searchReady: Promise<void> | null = null;
let searchIndex: SearchIndex | null = null;

const rejectPendingRequests = (error: Error): void => {
  for (const pending of pendingRequests.values()) {
    pending.reject(error);
  }
  pendingRequests.clear();
};

const resetWorker = (error: Error): void => {
  worker?.terminate();
  worker = null;
  searchReady = null;
  rejectPendingRequests(error);
};

const onWorkerMessage = (event: MessageEvent<protocol.SearchWorkerResponse>): void => {
  const response = event.data;
  const pending = pendingRequests.get(response.id);

  if (!pending) {
    return;
  }

  pendingRequests.delete(response.id);

  if (response.type === protocol.RESPONSE_TYPE_ERROR) {
    pending.reject(new Error(response.error));
  } else {
    pending.resolve(response);
  }
};

const getWorker = (): Worker => {
  if (worker !== null) {
    return worker;
  }

  const nextWorker = new Worker(`${ROOT_PATH}search-worker.js`, { type: 'module' });
  worker = nextWorker;
  nextWorker.addEventListener('message', onWorkerMessage);
  nextWorker.addEventListener(
    'error',
    event => {
      if (worker === nextWorker) {
        resetWorker(new Error(event.message || 'Search worker failed'));
      }
    },
    { once: true },
  );

  return nextWorker;
};

const sendRequest = <T extends protocol.SearchWorkerResponse>(
  request: protocol.SearchWorkerRequestPayload,
): Promise<T> => {
  const activeWorker = getWorker();
  const id = requestSequence.next();

  return new Promise<T>((resolve, reject) => {
    pendingRequests.set(id, {
      resolve: response => resolve(response as T),
      reject,
    });

    try {
      activeWorker.postMessage({ ...request, id });
    } catch (error: unknown) {
      pendingRequests.delete(id);
      reject(error instanceof Error ? error : new Error(String(error)));
    }
  });
};

const ensureSearchReady = (): Promise<void> => {
  if (searchReady !== null) {
    return searchReady;
  }

  if (searchIndex === null) {
    return Promise.reject(new Error('Search worker has not loaded its index'));
  }

  const ready = sendRequest<ReadyResponse>({
    type: protocol.REQUEST_TYPE_INITIALIZE_SEARCH,
    ...searchIndex,
  })
    .then(() => undefined)
    .catch(error => {
      if (searchReady === ready) {
        searchReady = null;
      }
      throw error;
    });

  searchReady = ready;
  return ready;
};

export const initializeSearch = async (
  rootPath: string,
  docUrls: string[],
  docs: Record<string, unknown>,
): Promise<void> => {
  if (searchReady === null) {
    searchIndex = { rootPath, docUrls, docs };
  }

  return ensureSearchReady();
};

export const searchInWorker = async (query: string): Promise<ArrayBuffer> => {
  const ready = ensureSearchReady();
  await ready;

  if (searchReady !== ready) {
    throw new Error('Search worker has not loaded its index');
  }

  const response = await sendRequest<SearchResultResponse>({
    type: protocol.REQUEST_TYPE_SEARCH,
    query,
  });

  return response.result;
};

export const matchInWorker = async (term: string, text: string): Promise<protocol.MarkMatchResult> => {
  const response = await sendRequest<MarkResultResponse>({
    type: protocol.REQUEST_TYPE_MATCH,
    term,
    text,
  });

  return response.result;
};

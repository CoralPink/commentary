import { ROOT_PATH } from '../constants.ts';
import {
  REQUEST_TYPE_INITIALIZE_SEARCH,
  REQUEST_TYPE_INITIALIZE_WASM,
  REQUEST_TYPE_MATCH,
  REQUEST_TYPE_SEARCH,
} from './searchWorkerProtocol.ts';

export type MarkMatchResult = {
  index: { start: number; end: number }[];
  hadMatch: boolean;
};

type WorkerResponse =
  | { type: 'ready'; id: number }
  | { type: 'search-result'; id: number; result: ArrayBuffer }
  | { type: 'mark-result'; id: number; result: MarkMatchResult }
  | { type: 'error'; id: number; error: string };

type PendingRequest = {
  resolve: (response: WorkerResponse) => void;
  reject: (error: Error) => void;
};

type WorkerRequest = Record<string, unknown> & { id: number };

let worker: Worker | null = null;
let nextRequestId = 0;
let wasmReady: Promise<void> | null = null;
let searchReady: Promise<void> | null = null;
const pendingRequests = new Map<number, PendingRequest>();

const rejectPendingRequests = (error: Error): void => {
  for (const pending of pendingRequests.values()) {
    pending.reject(error);
  }
  pendingRequests.clear();
};

const resetWorker = (error: Error): void => {
  worker?.terminate();
  worker = null;
  wasmReady = null;
  searchReady = null;
  rejectPendingRequests(error);
};

const onWorkerMessage = (event: MessageEvent<WorkerResponse>): void => {
  const response = event.data;
  const pending = pendingRequests.get(response.id);

  if (!pending) {
    return;
  }

  pendingRequests.delete(response.id);

  if (response.type === 'error') {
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
      resetWorker(new Error(event.message || 'Search worker failed'));
    },
    { once: true },
  );

  return nextWorker;
};

const sendRequest = <T extends WorkerResponse>(request: Omit<WorkerRequest, 'id'>): Promise<T> => {
  const activeWorker = getWorker();
  const id = ++nextRequestId;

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

const ensureWasm = (): Promise<void> => {
  if (wasmReady === null) {
    wasmReady = sendRequest<{ type: 'ready'; id: number }>({ type: REQUEST_TYPE_INITIALIZE_WASM })
      .then(() => undefined)
      .catch(error => {
        wasmReady = null;
        throw error;
      });
  }

  return wasmReady;
};

export const initializeSearch = async (
  rootPath: string,
  docUrls: string[],
  docs: Record<string, unknown>,
): Promise<void> => {
  await ensureWasm();

  if (searchReady === null) {
    searchReady = sendRequest<{ type: 'ready'; id: number }>({
      type: REQUEST_TYPE_INITIALIZE_SEARCH,
      rootPath,
      docUrls,
      docs,
    })
      .then(() => undefined)
      .catch(error => {
        searchReady = null;
        throw error;
      });
  }

  return searchReady;
};

export const searchInWorker = async (query: string): Promise<ArrayBuffer> => {
  if (searchReady === null) {
    throw new Error('Search worker has not loaded its index');
  }

  await searchReady;
  const response = await sendRequest<{ type: 'search-result'; id: number; result: ArrayBuffer }>({
    type: REQUEST_TYPE_SEARCH,
    query,
  });

  return response.result;
};

export const matchInWorker = async (term: string, text: string): Promise<MarkMatchResult> => {
  await ensureWasm();
  const response = await sendRequest<{ type: 'mark-result'; id: number; result: MarkMatchResult }>({
    type: REQUEST_TYPE_MATCH,
    term,
    text,
  });

  return response.result;
};

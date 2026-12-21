import type { UUID } from '@/utils/random.ts';

export const REQUEST_TYPE_INITIALIZE_SEARCH = 'initialize-search';
export const REQUEST_TYPE_SEARCH = 'search';
export const REQUEST_TYPE_MATCH = 'match';

export const RESPONSE_TYPE_READY = 'ready';
export const RESPONSE_TYPE_SEARCH_RESULT = 'search-result';
export const RESPONSE_TYPE_MARK_RESULT = 'mark-result';
export const RESPONSE_TYPE_ERROR = 'error';

export type MarkMatchResult = {
  index: { start: number; end: number }[];
  hadMatch: boolean;
};

export type SearchWorkerRequest =
  | {
      id: UUID;
      type: typeof REQUEST_TYPE_INITIALIZE_SEARCH;
      rootPath: string;
      docUrls: string[];
      docs: Record<string, unknown>;
    }
  | { id: UUID; type: typeof REQUEST_TYPE_SEARCH; query: string }
  | { id: UUID; type: typeof REQUEST_TYPE_MATCH; term: string; text: string };

export type SearchWorkerResponse =
  | { type: typeof RESPONSE_TYPE_READY; id: UUID }
  | { type: typeof RESPONSE_TYPE_SEARCH_RESULT; id: UUID; result: ArrayBuffer }
  | { type: typeof RESPONSE_TYPE_MARK_RESULT; id: UUID; result: MarkMatchResult }
  | { type: typeof RESPONSE_TYPE_ERROR; id: UUID; error: string };

export type SearchWorkerRequestPayload = SearchWorkerRequest extends infer Request
  ? Request extends { id: UUID }
    ? Omit<Request, 'id'>
    : never
  : never;

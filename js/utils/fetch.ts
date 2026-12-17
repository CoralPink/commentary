import type { AbortableOptions } from './type.ts';

const FETCH_TIMEOUT = 9000;

type NativeCompressionFormat = ConstructorParameters<typeof DecompressionStream>[0];
type SupportedCompressionFormat = NativeCompressionFormat | 'brotli';

const mergeSignals = (...signals: Array<AbortSignal | undefined>) =>
  AbortSignal.any(signals.filter(Boolean) as AbortSignal[]);

export const fetchWithTimeout = (url: string, options: AbortableOptions = {}): Promise<Response> => {
  const signal = mergeSignals(options.signal, AbortSignal.timeout(FETCH_TIMEOUT));

  return fetch(url, { signal });
};

export const fetchText = async (url: string, options: AbortableOptions = {}): Promise<string> => {
  const response = await fetchWithTimeout(url, options);

  if (!response.ok) {
    throw new Error(`Failed to fetch ${url}: HTTP ${response.status}`);
  }
  return response.text();
};

/**
 * Determine whether the browser supports Brotli decompression.
 *
 * Feature detection is used because browser support varies by browser and version.
 *
 * refs: https://developer.mozilla.org/ja/docs/Web/API/DecompressionStream
 */
const isBrotliSupported = (): boolean => {
  // While relying on try/catch is a bit “rough,”
  // it's currently the most reliable method for handling browser differences.
  try {
    // oxlint-disable-next-line eslint/no-new -- Detect native Brotli support.
    new DecompressionStream('brotli');
    return true;
  } catch {
    return false;
  }
};

export const fetchAndDecompress = async (url: string, options: AbortableOptions = {}): Promise<ArrayBuffer> => {
  const brotliSupported = isBrotliSupported();
  const response = await fetchWithTimeout(`${url}${brotliSupported ? '.br' : '.gz'}`, options);

  if (!response.body) {
    throw new Error('Response body is null');
  }

  const format: SupportedCompressionFormat = brotliSupported ? 'brotli' : 'gzip';

  return await new Response(
    response.body.pipeThrough(new DecompressionStream(format as NativeCompressionFormat)),
  ).arrayBuffer();
};

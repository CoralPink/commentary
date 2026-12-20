declare const self: ServiceWorkerGlobalScope;

export const CACHE_VERSION = 'v12.1.0';
export const CACHE_URL = '/commentary/';

const FALLBACK_IMAGE = 'favicon.png';

const installList = [
  'favicon.png',
  'favicon.svg',

  'initialize.js',
  'navigation.js',

  'pagelist.html',

  'css/general.css',
  'css/style.css',
  'css/catppuccin/latte.css',
  'css/catppuccin/macchiato.css',

  'woff2/OpenSans-BoldItalic.woff2',
  'woff2/OpenSans-Italic.woff2',
  'woff2/FiraCode-VF.woff2',
] as const;

// Do not cache the specified destination
const skipDestination = new Set<RequestDestination>(['document', 'image', 'video', 'audio']);
// Cache regardless of the destination
const useCacheFiles = new Set(['favicon.png', 'favicon.svg', 'manifest.json', 'pagelist.html']);
// Cache this extension even if the destination is ''.
const cacheableExtensions = new Set(['wasm', 'br', 'gz']);

type PreloadResponsePromise = Promise<Response | undefined>;
type NetworkStrategyResult = Promise<Response>;

const extractVersionParts = (cacheName: string): { major: number; minor: number } | null => {
  const m = cacheName.match(/^v(\d+)\.(\d+)/);

  if (!m) {
    return null;
  }
  return { major: Number(m[1]), minor: Number(m[2]) };
};

const shouldSkipWaiting = (cacheList: string[]): boolean => {
  const target = extractVersionParts(CACHE_VERSION);

  if (!target) {
    return false;
  }

  return cacheList.some(cacheName => {
    const current = extractVersionParts(cacheName);

    if (!current) {
      return false;
    }
    return current.major < target.major || (current.major === target.major && current.minor < target.minor);
  });
};

self.addEventListener('install', (event: ExtendableEvent): void => {
  event.waitUntil(
    (async (): Promise<void> => {
      if (shouldSkipWaiting(await caches.keys())) {
        await self.skipWaiting();
      }

      const cache = await caches.open(CACHE_VERSION);

      await Promise.all(
        installList.map(path =>
          cache.add(CACHE_URL + path).catch(e => {
            console.warn('Precache failed:', path, e);
          }),
        ),
      );
    })(),
  );
});

const deleteOldCaches = async (): Promise<void> => {
  const keyList = await caches.keys();
  const cachesToDelete = keyList.filter(key => key.startsWith('v') && key !== CACHE_VERSION);

  await Promise.all(cachesToDelete.map(key => caches.delete(key)));
};

const enablePreload = async (): Promise<void> => {
  if ('navigationPreload' in self.registration) {
    await self.registration.navigationPreload.enable();
  }
};

self.addEventListener('activate', (event: ExtendableEvent): void => {
  event.waitUntil(Promise.all([self.clients.claim(), enablePreload(), deleteOldCaches()]));
});

const putInCache = async (request: Request, response: Response): Promise<void> => {
  try {
    const copy = response.clone();
    const cache = await caches.open(CACHE_VERSION);
    await cache.put(request, copy);
  } catch (error) {
    console.warn('Cache write failed:', request.url, error);
  }
};

const isCacheableResponse = (response: Response): boolean => response.ok && response.status !== 206;

const normalizeUrl = (request: Request, url: URL): Request => {
  const fileName = url.pathname.split('/').pop();

  // Rewrite the code to always use the top-level directory.
  if (fileName && useCacheFiles.has(fileName)) {
    return new Request(self.location.origin + CACHE_URL + fileName);
  }

  return request;
};

const isBypassRequest = (request: Request): boolean => {
  if (request.destination === 'video' || request.destination === 'audio') {
    return true;
  }

  if (request.headers.has('range')) {
    return true;
  }
  return false;
};

const shouldCache = (request: Request, url: URL): boolean => {
  const fileName = url.pathname.split('/').pop();

  if (fileName == undefined) {
    return false;
  }

  if (useCacheFiles.has(fileName)) {
    return true;
  }

  if (skipDestination.has(request.destination)) {
    return false;
  }

  if (request.destination !== '') {
    return true;
  }

  return cacheableExtensions.has(fileName.split('.').pop() ?? '');
};

const handleRequest = async (event: FetchEvent, request: Request, url: URL): NetworkStrategyResult => {
  const preload: PreloadResponsePromise = event.preloadResponse?.catch(() => undefined);
  const useCache = shouldCache(request, url);

  if (useCache) {
    const cached = await caches.match(request);
    if (cached) {
      return cached;
    }
  }

  let response: Response;
  try {
    response = (await preload) ?? (await fetch(request));
  } catch (error) {
    // URL normalization can replace the request and lose its original destination.
    if (event.request.destination === 'image') {
      const fallback = await caches.match(`${CACHE_URL}${FALLBACK_IMAGE}`);

      if (fallback) {
        return fallback;
      }
    }

    throw error;
  }

  if (useCache && isCacheableResponse(response)) {
    event.waitUntil(putInCache(request, response));
  }

  return response;
};

self.addEventListener('fetch', (event: FetchEvent): void => {
  const url = new URL(event.request.url);

  // Cross origins are not processed
  if (url.origin !== self.location.origin) {
    return;
  }

  const request = normalizeUrl(event.request, url);

  if (isBypassRequest(request)) {
    return;
  }

  event.respondWith(handleRequest(event, request, url));
});

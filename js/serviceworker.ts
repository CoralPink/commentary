declare const self: ServiceWorkerGlobalScope;

export const CACHE_VERSION = 'v12.0.0';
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

const handleNavigation = async (request: Request, preloadResponse: PreloadResponsePromise): NetworkStrategyResult =>
  (await preloadResponse) ?? fetch(request);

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

const cacheHandler = async (
  event: FetchEvent,
  request: Request,
  preloadResponse: PreloadResponsePromise,
): NetworkStrategyResult => {
  const responseFromCache = await caches.match(request);

  if (responseFromCache) {
    return responseFromCache;
  }

  let response: Response;

  try {
    response = (await preloadResponse) ?? (await fetch(request));
  } catch (error) {
    const fallbackResponse = await caches.match(`${CACHE_URL}${FALLBACK_IMAGE}`);

    if (fallbackResponse) {
      return fallbackResponse;
    }

    // when even the fallback response is not available,
    // there is nothing we can do, but we must always return a Response object
    return new Response(`Network error happened: ${String(error)}`, {
      status: 408,
      headers: { 'Content-Type': 'text/plain' },
    });
  }

  if (isCacheableResponse(response)) {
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

  const preload = event.preloadResponse?.catch(() => undefined);
  event.respondWith(
    shouldCache(request, url) ? cacheHandler(event, request, preload) : handleNavigation(request, preload),
  );
});

// @vitest-environment happy-dom

import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { getUUID, type UUID } from '@/utils/random.ts';

const mocks = vi.hoisted(() => ({
  bootSidebar: vi.fn(),
  bootTableOfContents: vi.fn(),
  startupSearch: vi.fn(),
  initTableOfContents: vi.fn(),
  initMark: vi.fn(),
  hiddenSearch: vi.fn(),
  scheduleJob: vi.fn(),
  prepareForNextCycle: vi.fn<() => UUID>(),
  isCurrentCycle: vi.fn(() => true),
  registerServiceWorker: vi.fn(),
  cycle: crypto.randomUUID() as UUID,
}));

vi.mock('@/constants.ts', () => ({
  CONTENT_READY: 'content-ready',
  ROOT_PATH: '/assets/',
}));

vi.mock('@/search/mark.ts', () => ({
  initMark: mocks.initMark,
}));

vi.mock('@/search/searcher.ts', () => ({
  hiddenSearch: mocks.hiddenSearch,
  startupSearch: mocks.startupSearch,
}));

vi.mock('@/sidebar.ts', () => ({
  bootSidebar: mocks.bootSidebar,
}));

vi.mock('@/table-of-contents.ts', () => ({
  bootTableOfContents: mocks.bootTableOfContents,
  initTableOfContents: mocks.initTableOfContents,
}));

vi.mock('@/extensions/element.ts', () => ({
  ELEMENT_MEDIA_SLIDER: 'media-slider',
  ELEMENT_YOUTUBE: 'youtube-video',
}));

vi.mock('@/utils/platform.ts', () => ({
  isWebkitBased: () => false,
}));

vi.mock('../utils/pulse.ts', () => ({
  scheduleJob: (job: () => void) => {
    mocks.scheduleJob(job);
    job();
  },
  prepareForNextCycle: mocks.prepareForNextCycle,
  isCurrentCycle: (expectedCycle: UUID) => expectedCycle === mocks.cycle,
}));

describe('initialize', () => {
  let serviceWorkerDescriptor: PropertyDescriptor | undefined;

  beforeAll(async () => {
    serviceWorkerDescriptor = Object.getOwnPropertyDescriptor(navigator, 'serviceWorker');

    mocks.registerServiceWorker.mockClear();
    mocks.registerServiceWorker.mockResolvedValue(undefined);

    Object.defineProperty(navigator, 'serviceWorker', {
      configurable: true,
      value: {
        register: mocks.registerServiceWorker,
      },
    });

    await import('@/initialize.ts');

    expect(mocks.registerServiceWorker).toHaveBeenCalledOnce();
  });

  beforeEach(() => {
    mocks.bootSidebar.mockClear();
    mocks.bootTableOfContents.mockClear();
    mocks.startupSearch.mockClear();
    mocks.initTableOfContents.mockClear();
    mocks.initMark.mockClear();
    mocks.hiddenSearch.mockClear();
    mocks.scheduleJob.mockClear();

    mocks.cycle = getUUID();
    mocks.prepareForNextCycle.mockImplementation(() => {
      mocks.cycle = getUUID();
      return mocks.cycle;
    });
  });

  afterAll(() => {
    if (serviceWorkerDescriptor) {
      Object.defineProperty(navigator, 'serviceWorker', serviceWorkerDescriptor);
    } else {
      Reflect.deleteProperty(navigator, 'serviceWorker');
    }
  });

  it('boots the page on DOMContentLoaded and disposes the previous article on CONTENT_READY', () => {
    const disposeTableOfContents = vi.fn();
    mocks.initTableOfContents.mockReturnValue(disposeTableOfContents);

    const article = document.createElement('article');
    article.id = 'article';
    document.body.append(article);

    document.dispatchEvent(new Event('DOMContentLoaded'));

    expect(mocks.bootSidebar).toHaveBeenCalledWith(article, mocks.cycle);
    expect(mocks.bootTableOfContents).toHaveBeenCalledWith(article, mocks.cycle);
    expect(mocks.startupSearch).toHaveBeenCalledWith(article, mocks.cycle);

    expect(mocks.initTableOfContents).toHaveBeenCalledOnce();

    article.dispatchEvent(new Event('content-ready', { bubbles: true }));

    expect(disposeTableOfContents).toHaveBeenCalledOnce();

    expect(mocks.hiddenSearch).toHaveBeenCalledWith(article, mocks.cycle);
    expect(mocks.initMark).toHaveBeenCalledWith(article, mocks.cycle);
    expect(mocks.initTableOfContents).toHaveBeenCalledTimes(2);
    expect(mocks.prepareForNextCycle).toHaveBeenCalledTimes(2);

    article.remove();
  });
});

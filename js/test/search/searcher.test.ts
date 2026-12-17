// @vitest-environment happy-dom

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { startupSearch } from '@/search/searcher.ts';

const mocks = vi.hoisted(() => ({
  popoverOpen: false,

  initializeSearch: vi.fn<(rootPath: string, docUrls: string[], docs: Record<string, unknown>) => Promise<void>>(),
  searchInWorker: vi.fn<(query: string) => Promise<ArrayBuffer>>(),

  loadStyleSheet: vi.fn<() => Promise<void>>(),
  fetchAndDecompress: vi.fn<() => Promise<ArrayBuffer>>(),

  resultsClear: vi.fn(),
  resultsUpdate: vi.fn(),
  focusFirstResult: vi.fn(),
  toastError: vi.fn(),
}));

vi.mock('@/search/worker/client.ts', () => ({
  initializeSearch: mocks.initializeSearch,
  searchInWorker: mocks.searchInWorker,
}));

vi.mock('@/constants.ts', () => ({
  ROOT_PATH: '/',
}));

vi.mock('@/search/helper.ts', () => ({
  getSearchButton: () => document.querySelector('#search-btn'),
  getSearchPop: () => document.querySelector('#search-pop'),
  getSearchBar: () => document.querySelector('#searchbar'),
  isSearchPopoverOpen: () => mocks.popoverOpen,
  requireElement: (id: string) => document.getElementById(id),
}));

vi.mock('@/search/results.ts', () => ({
  SearchResults: class extends HTMLElement {
    clear(): void {
      mocks.resultsClear();
    }

    update(html: string): void {
      mocks.resultsUpdate(html);
    }

    focusFirstResult(): void {
      mocks.focusFirstResult();
    }
  },
}));

vi.mock('@/utils/css-loader.ts', () => ({
  loadStyleSheet: mocks.loadStyleSheet,
}));

vi.mock('@/utils/fetch.ts', () => ({
  fetchAndDecompress: mocks.fetchAndDecompress,
}));

vi.mock('@/utils/toast.ts', () => ({
  default: {
    error: mocks.toastError,
  },
}));

const makeSearchResult = (header: string, html: string): ArrayBuffer => {
  const encoder = new TextEncoder();
  const headerBytes = encoder.encode(header);
  const htmlBytes = encoder.encode(html);
  const result = new Uint8Array(8 + headerBytes.length + htmlBytes.length);
  const view = new DataView(result.buffer);

  view.setUint32(0, headerBytes.length, true);
  view.setUint32(4, htmlBytes.length, true);
  result.set(headerBytes, 8);
  result.set(htmlBytes, 8 + headerBytes.length);

  return result.buffer;
};

describe('searcher', () => {
  beforeEach(() => {
    mocks.popoverOpen = false;

    mocks.initializeSearch.mockReset().mockResolvedValue(undefined);
    mocks.searchInWorker.mockReset().mockResolvedValue(makeSearchResult('Search results', '<li>Result</li>'));

    mocks.loadStyleSheet.mockReset().mockResolvedValue(undefined);
    mocks.fetchAndDecompress.mockReset();
    mocks.resultsClear.mockReset();
    mocks.resultsUpdate.mockReset();
    mocks.focusFirstResult.mockReset();
    mocks.toastError.mockReset();

    document.body.innerHTML = `
      <button type="button" data-target="search" id="search-btn" class="icon-button" title="Toggle Search Box (Shortkey: / )" aria-label="Toggle Search Box" aria-keyshortcuts="/" aria-controls="search-pop">
        <div class="icon-search fa-icon"></div>
      </button>

      <div popover id="search-pop">
        <input type="search" id="searchbar" name="searchbar" placeholder="Search this book ..." role="combobox"
          aria-label="Search this book" aria-expanded="false" aria-controls="results-body" aria-describedby="results-header">
        <div id="results-header" aria-live="polite"></div>
        <results-list id="results-body" role="listbox"></results-list>
      </div>
    `;

    const popover = document.querySelector<HTMLElement>('#search-pop')!;
    popover.showPopover = vi.fn(() => {
      mocks.popoverOpen = true;
    });
    popover.hidePopover = vi.fn(() => {
      mocks.popoverOpen = false;
    });

    const searchBar = document.querySelector<HTMLInputElement>('#searchbar')!;
    searchBar.select = vi.fn();

    const index = {
      doc_urls: ['/page.html'],
      index: {
        documentStore: {
          docs: { '0': { title: 'Page' } },
        },
      },
    };

    mocks.fetchAndDecompress.mockResolvedValue(new TextEncoder().encode(JSON.stringify(index)).buffer);
  });

  it('loads search, displays results, handles keys, and removes input listeners when closed', async () => {
    const button = document.querySelector<HTMLButtonElement>('#search-btn')!;
    const popover = document.querySelector<HTMLElement>('#search-pop')!;
    const searchBar = document.querySelector<HTMLInputElement>('#searchbar')!;
    const header = document.querySelector<HTMLDivElement>('#results-header')!;

    let finishInitialization!: () => void;
    mocks.initializeSearch.mockReturnValueOnce(
      new Promise(resolve => {
        finishInitialization = resolve;
      }),
    );
    let finishStyles!: () => void;
    mocks.loadStyleSheet.mockReturnValueOnce(
      new Promise(resolve => {
        finishStyles = resolve;
      }),
    );

    startupSearch();

    button.click();

    await vi.waitFor(() => expect(mocks.initializeSearch).toHaveBeenCalledOnce());
    button.click();
    document.dispatchEvent(new KeyboardEvent('keyup', { key: '/' }));
    expect(popover.showPopover).not.toHaveBeenCalled();
    expect(mocks.searchInWorker).not.toHaveBeenCalled();
    expect(mocks.fetchAndDecompress).toHaveBeenCalledOnce();
    finishInitialization();
    await Promise.resolve();
    expect(popover.showPopover).not.toHaveBeenCalled();
    finishStyles();

    await vi.waitFor(() => {
      expect(popover.showPopover).toHaveBeenCalledOnce();
    });

    expect(mocks.initializeSearch).toHaveBeenCalledOnce();
    expect(mocks.initializeSearch).toHaveBeenCalledWith('/', ['/page.html'], { '0': { title: 'Page' } });
    expect(mocks.fetchAndDecompress).toHaveBeenCalledWith('/searchindex.json');
    expect(mocks.loadStyleSheet).toHaveBeenCalledWith('/css/search.css');
    expect(button.ariaExpanded).toBe('true');
    expect(button.disabled).toBe(true);
    button.click();
    expect(popover.showPopover).toHaveBeenCalledOnce();
    expect(searchBar.select).toHaveBeenCalledOnce();

    searchBar.value = 'query';
    searchBar.dispatchEvent(new Event('input'));

    await vi.waitFor(() => {
      expect(mocks.searchInWorker).toHaveBeenCalledWith('query');
      expect(header.textContent).toBe('Search results');
    });
    expect(mocks.resultsUpdate).toHaveBeenCalledWith('<li>Result</li>');

    const keydown = new KeyboardEvent('keydown', {
      key: 'ArrowDown',
      cancelable: true,
    });
    searchBar.dispatchEvent(keydown);

    expect(keydown.defaultPrevented).toBe(true);
    await vi.waitFor(() => expect(mocks.focusFirstResult).toHaveBeenCalledOnce());

    const searchCallsBeforeClose = mocks.searchInWorker.mock.calls.length;

    document.dispatchEvent(new KeyboardEvent('keyup', { key: 'Escape' }));

    expect(popover.hidePopover).toHaveBeenCalledOnce();
    expect(button.ariaExpanded).toBe('false');
    expect(button.disabled).toBe(false);

    searchBar.dispatchEvent(new Event('input'));
    await Promise.resolve();
    expect(mocks.searchInWorker).toHaveBeenCalledTimes(searchCallsBeforeClose);

    button.click();
    let resolveSearch!: (result: ArrayBuffer) => void;
    mocks.searchInWorker.mockReturnValueOnce(
      new Promise(resolve => {
        resolveSearch = resolve;
      }),
    );
    searchBar.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', cancelable: true }));

    // Native toggle events expose newState directly.
    mocks.popoverOpen = false;
    popover.dispatchEvent(Object.assign(new Event('toggle'), { oldState: 'open', newState: 'closed' }));
    expect(button.ariaExpanded).toBe('false');
    expect(button.disabled).toBe(false);
    button.click();
    const updatesBeforeResponse = mocks.resultsUpdate.mock.calls.length;
    resolveSearch(makeSearchResult('Old results', '<li>Old</li>'));
    await Promise.resolve();
    expect(mocks.resultsUpdate).toHaveBeenCalledTimes(updatesBeforeResponse);
    expect(mocks.focusFirstResult).toHaveBeenCalledOnce();

    mocks.searchInWorker.mockReturnValueOnce(
      new Promise(resolve => {
        resolveSearch = resolve;
      }),
    );
    searchBar.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', cancelable: true }));
    popover.dispatchEvent(Object.assign(new Event('beforetoggle'), { oldState: 'open', newState: 'closed' }));
    mocks.popoverOpen = false;
    button.click();
    resolveSearch(makeSearchResult('Old results', '<li>Old</li>'));
    await Promise.resolve();
    expect(mocks.resultsUpdate).toHaveBeenCalledTimes(updatesBeforeResponse);
    expect(mocks.focusFirstResult).toHaveBeenCalledOnce();

    vi.useFakeTimers();
    try {
      for (const key of ['Enter', 'ArrowDown']) {
        const searchesBefore = mocks.searchInWorker.mock.calls.length;
        const focusesBefore = mocks.focusFirstResult.mock.calls.length;
        mocks.searchInWorker.mockReturnValueOnce(
          new Promise(resolve => {
            resolveSearch = resolve;
          }),
        );
        searchBar.dispatchEvent(new Event('input'));
        searchBar.dispatchEvent(new KeyboardEvent('keydown', { key, cancelable: true }));
        await vi.advanceTimersByTimeAsync(100);
        expect(mocks.searchInWorker).toHaveBeenCalledTimes(searchesBefore + 1);

        resolveSearch(makeSearchResult('Search results', '<li>Result</li>'));
        await Promise.resolve();
        expect(mocks.focusFirstResult).toHaveBeenCalledTimes(focusesBefore + 1);
      }

      const focusesBefore = mocks.focusFirstResult.mock.calls.length;
      mocks.searchInWorker.mockReturnValueOnce(
        new Promise(resolve => {
          resolveSearch = resolve;
        }),
      );
      searchBar.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', cancelable: true }));
      searchBar.dispatchEvent(new Event('input'));
      resolveSearch(makeSearchResult('Old results', '<li>Old</li>'));
      await Promise.resolve();
      expect(mocks.focusFirstResult).toHaveBeenCalledTimes(focusesBefore);
      await vi.advanceTimersByTimeAsync(80);
      expect(mocks.focusFirstResult).toHaveBeenCalledTimes(focusesBefore);
    } finally {
      vi.useRealTimers();
    }
  });
});

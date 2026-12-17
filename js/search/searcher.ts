import { ROOT_PATH } from '@/constants.ts';
import * as helper from './helper.ts';
import { SearchResults } from './results.ts';
import { initializeSearch, searchInWorker } from './worker/client.ts';

import { loadStyleSheet } from '@/utils/css-loader.ts';
import { fetchAndDecompress } from '@/utils/fetch.ts';
import { listenToInputEvents } from '@/utils/input.ts';
import toast from '@/utils/toast.ts';

const FILE_STYLE_SEARCH = 'css/search.css';
const FILE_INDEX = 'searchindex.json';

const LENGTH_FIELD_SIZE = 4; // 4byte: Uint32

const RESULT_HEADER_LEN_POSITION = 0;
const RESULT_HTML_LEN_POSITION = LENGTH_FIELD_SIZE * 1;
const RESULT_DATA_START = LENGTH_FIELD_SIZE * 2;

const TARGET_RESULTS_HEADER = 'results-header';
const TARGET_RESULTS_BODY = 'results-body';

let searchButton: HTMLButtonElement;
let resultsHeader: HTMLDivElement;
let resultsList: SearchResults;
let searchAbort: AbortController | null = null;
let latestSearchId = 0;
let focusSearchId: number | null = null;

const showResults = (buffer: ArrayBuffer): void => {
  const bytes = new Uint8Array(buffer);
  const dv = new DataView(bytes.buffer);

  const headerLen = dv.getUint32(RESULT_HEADER_LEN_POSITION, true);
  const htmlLen = dv.getUint32(RESULT_HTML_LEN_POSITION, true);

  resultsHeader.textContent = new TextDecoder().decode(
    bytes.subarray(RESULT_DATA_START, RESULT_DATA_START + headerLen),
  );

  if (htmlLen === 0) {
    resultsList.clear();
    return;
  }

  const htmlStart = RESULT_DATA_START + headerLen;
  const htmlEnd = htmlStart + htmlLen;

  resultsList.update(new TextDecoder().decode(bytes.subarray(htmlStart, htmlEnd)));
};

const search = (focusResult = false): void => {
  const id = ++latestSearchId;

  focusSearchId = focusResult ? id : null;

  void searchInWorker(helper.getSearchBar().value)
    .then(result => {
      if (id !== latestSearchId) {
        return;
      }

      showResults(result);
      if (focusSearchId === id) {
        focusSearchId = null;
        resultsList.focusFirstResult();
      }
    })
    .catch((error: unknown) => console.error('Search worker failed:', error));
};

const finishSearch = (): void => {
  searchButton.ariaExpanded = 'false';
  searchButton.disabled = false;

  if (searchAbort === null) {
    return;
  }

  latestSearchId++;
  focusSearchId = null;
  searchAbort.abort();
  searchAbort = null;
};

export const hiddenSearch = (): void => {
  helper.getSearchPop().hidePopover();

  finishSearch();
};

const closedPopover = (ev: Event): void => {
  const toggleEvent = ev as ToggleEvent;

  if (toggleEvent.newState === 'closed') {
    finishSearch();
  }
};

const searchbarOnKeydown = (ev: KeyboardEvent, cancelPendingInput: () => void): void => {
  if (!(ev.key === 'ArrowDown' || ev.key === 'Enter')) {
    return;
  }

  ev.preventDefault();
  cancelPendingInput();

  search(true);
};

const showSearch = (): void => {
  if (helper.isSearchPopoverOpen()) {
    return;
  }

  searchButton.ariaExpanded = 'true';

  const elmPop = helper.getSearchPop();
  elmPop.showPopover();
  searchButton.disabled = true;

  const elmSearchBar = helper.getSearchBar();
  elmSearchBar.select();

  searchAbort = new AbortController();

  const cancelPendingInput: () => void = listenToInputEvents(elmSearchBar, searchAbort.signal, search, ev =>
    searchbarOnKeydown(ev, cancelPendingInput),
  );

  elmSearchBar.addEventListener(
    'input',
    () => {
      latestSearchId++;
      focusSearchId = null;
    },
    {
      passive: true,
      signal: searchAbort.signal,
    },
  );

  elmPop.addEventListener('toggle', closedPopover, {
    passive: true,
    signal: searchAbort.signal,
  });

  // Invalidate requests as soon as closing starts, even if toggle events coalesce.
  elmPop.addEventListener('beforetoggle', closedPopover, {
    passive: true,
    signal: searchAbort.signal,
  });
};

const startSearchfromKey = (ev: KeyboardEvent): void => {
  switch (ev.key) {
    case '/':
    case 's':
    case 'S':
      showSearch();
      break;

    case 'Escape':
      hiddenSearch();
      break;
  }
};

const bootSearch = async (): Promise<void> => {
  const cssPromise = loadStyleSheet(`${ROOT_PATH}${FILE_STYLE_SEARCH}`);
  const jsonPromise = fetchAndDecompress(`${ROOT_PATH}${FILE_INDEX}`);

  document.removeEventListener('keyup', bootSearchFromKey);

  searchButton.removeEventListener('click', bootSearch);

  try {
    const initialize = async (): Promise<void> => {
      const buf = await jsonPromise;
      const data = JSON.parse(new TextDecoder().decode(buf));

      if (!data.doc_urls || !data.index.documentStore.docs) {
        throw new Error('Missing required search data fields');
      }

      customElements.define('results-list', SearchResults);

      resultsHeader = helper.requireElement(TARGET_RESULTS_HEADER, HTMLDivElement);
      resultsList = helper.requireElement(TARGET_RESULTS_BODY, SearchResults);

      await initializeSearch(ROOT_PATH, data.doc_urls, data.index.documentStore.docs);
    };

    await Promise.all([cssPromise, initialize()]);

    searchButton.addEventListener('click', showSearch, {
      passive: true,
    });

    document.addEventListener('keyup', startSearchfromKey, {
      passive: true,
    });

    showSearch();
  } catch (e: unknown) {
    searchButton.style.display = 'none';

    console.error('Error during initialization:', e);
    toast.error('Search is currently unavailable.');
  }
};

const bootSearchFromKey = (ev: KeyboardEvent): void => {
  switch (ev.key) {
    case '/':
    case 's':
    case 'S':
      void bootSearch();
      break;
  }
};

export const startupSearch = (): void => {
  searchButton = helper.getSearchButton();

  searchButton.addEventListener('click', bootSearch, {
    once: true,
    passive: true,
  });

  document.addEventListener('keyup', bootSearchFromKey, {
    passive: true,
  });
};

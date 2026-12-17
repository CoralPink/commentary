const TARGET_SEARCH_BUTTON = 'search-btn';
const TARGET_SEARCH_POP = 'search-pop';
const TARGET_SEARCH_BAR = 'searchbar';

export const requireElement = <T extends HTMLElement>(id: string, ctor: new () => T): T => {
  const elm = document.getElementById(id);

  if (elm === null) {
    throw new Error(`Element not found: #${id}`);
  }
  if (!(elm instanceof ctor)) {
    throw new Error(`Expected ${ctor.name} for #${id}`);
  }
  return elm;
};

export const getSearchButton = (): HTMLButtonElement => requireElement(TARGET_SEARCH_BUTTON, HTMLButtonElement);
export const getSearchPop = (): HTMLDivElement => requireElement(TARGET_SEARCH_POP, HTMLDivElement);
export const getSearchBar = (): HTMLInputElement => requireElement(TARGET_SEARCH_BAR, HTMLInputElement);

// NOTE: I'd rather not, but I have to use `getElementById` every time.
export const isSearchPopoverOpen = (): boolean => getSearchPop().matches(':popover-open') ?? false;

import { ROOT_PATH } from '../constants.ts';
import type { Disposer } from './types.ts';

import { loadStyleSheet } from '../utils/css-loader.ts';
import { fillFootnotePopup } from './footnote-content.ts';

const FILE_STYLE_FOOTNOTE = 'css/footnote.css';

const getAnchorName = (id: string): string => `--footnote-anchor-${id}`;

const getFootnoteId = (button: HTMLButtonElement): string | null => {
  const href = button.dataset['href'];

  if (href === undefined) {
    return null;
  }

  return href.slice(1);
};

const createPopoverElement = (id: string): HTMLElement => {
  const el = document.createElement('aside');

  el.popover = 'auto';
  el.className = 'ft-pop';
  el.role = 'dialog';
  el.style.positionAnchor = getAnchorName(id);

  const footnote = document.getElementById(id);

  if (footnote === null) {
    throw new Error(`footnote for ${id} does not exist.`);
  }

  fillFootnotePopup(el, footnote, () => el.hidePopover());

  return el;
};

const createPopover = (button: HTMLButtonElement): void => {
  const id = getFootnoteId(button);

  if (id === null) {
    throw new Error('missing footnote ID.');
  }

  const pop = createPopoverElement(id);

  button.ariaExpanded = 'true';
  button.style.anchorName = getAnchorName(id);
  button.ariaControlsElements = [pop];

  pop.addEventListener(
    'toggle',
    (ev: ToggleEvent) => {
      if (ev.newState !== 'closed') {
        return;
      }

      button.ariaExpanded = 'false';
      button.ariaControlsElements = null;

      pop.remove();
    },
    { passive: true },
  );

  document.body.append(pop);
  pop.showPopover();
};

const handleFootnoteClick = (ev: Event): void => {
  const button = ev.target;

  if (!(button instanceof HTMLButtonElement)) {
    return;
  }

  createPopover(button);
};

export const initialize = (html: HTMLElement): Disposer => {
  void loadStyleSheet(`${ROOT_PATH}${FILE_STYLE_FOOTNOTE}`).catch((err: unknown) => {
    console.error('Failed to load Footnote Style...', err);
  });

  const ac = new AbortController();

  for (const x of html.querySelectorAll('sup.ft-reference')) {
    x.addEventListener('click', handleFootnoteClick, {
      passive: true,
      signal: ac.signal,
    });
  }

  return () => {
    ac.abort();
  };
};

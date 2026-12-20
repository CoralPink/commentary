import { ROOT_PATH } from '../constants.ts';
import type { Disposer } from './types.ts';

import { loadStyleSheet } from '../utils/css-loader.ts';
import { createAbortScope } from '../utils/abort-scope.ts';
import { fillFootnotePopup } from './footnote-content.ts';

const FILE_STYLE_FOOTNOTE = 'css/footnote-legacy.css';

const POSITION_GAP = 10;

let activeFootnoteClose: (() => void) | null = null;

const footnoteEventScope = createAbortScope();

const calcTop = (target: HTMLElement, pop: HTMLElement): number => {
  const rect = target.getBoundingClientRect();
  const popHeight = pop.offsetHeight;

  const top = rect.bottom + POSITION_GAP;

  // Flip above if overflowing viewport bottom
  if (top + popHeight > globalThis.innerHeight - POSITION_GAP) {
    return rect.top - popHeight - POSITION_GAP;
  }
  return top;
};

const closeFootnotePop = (target: HTMLElement, elm: HTMLElement): void => {
  target.ariaExpanded = null;
  target.ariaControlsElements = null;

  elm.remove();
};

const handleFootnoteClick = (ev: Event): void => {
  const target = ev.target;

  if (!(target instanceof HTMLElement)) {
    return;
  }

  const href = target.getAttribute('data-href');

  if (!href) {
    return;
  }

  const ftId = href.slice(1);
  const popIdStr = `popover-${ftId}`;

  // If this pop is already open, do nothing
  if (document.getElementById(popIdStr)) {
    return;
  }

  const pop = document.createElement('aside');

  pop.classList.add('ft-pop');
  pop.role = 'dialog';
  pop.id = popIdStr;

  const footnote = document.getElementById(ftId);

  if (footnote === null) {
    console.error(`footnote for ${ftId} does not exist.`);
    return;
  }

  activeFootnoteClose?.();

  const close = () => {
    footnoteEventScope.dispose();
    closeFootnotePop(target, pop);

    if (activeFootnoteClose === close) {
      activeFootnoteClose = null;
    }
  };

  fillFootnotePopup(pop, footnote, close);
  document.body.append(pop);
  activeFootnoteClose = close;

  requestAnimationFrame(() => {
    if (!pop.isConnected) {
      return;
    }
    pop.style.top = `${calcTop(target, pop) + globalThis.scrollY}px`;

    target.ariaExpanded = 'true';
    target.ariaControlsElements = [pop];
  });

  document.addEventListener(
    'click',
    (pe: PointerEvent) => {
      if (!(pe.target instanceof Node)) {
        return;
      }
      if (pop.contains(pe.target) || target === pe.target) {
        return;
      }
      close();
    },
    {
      passive: true,
      signal: footnoteEventScope.begin(),
    },
  );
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
    activeFootnoteClose?.();
  };
};

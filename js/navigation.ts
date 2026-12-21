import { CONTENT_READY } from './constants.ts';
import { type NavigationContext, prepareNavigation } from './context.ts';
import navigationState from './navigation-store.ts';
import { bootThemeColor } from './theme-selector.ts';
import { CACHE_VERSION, VERSION_REQUEST, VERSION_RESPONSE } from './worker-version.ts';

import { setHTML } from './utils/html-sanitizer.ts';
import toast from './utils/toast.ts';

const PAGE_NO_TITLE = '(No Title) - Commentary of Dotfiles';

const resolveTitle = (title: string | null): string => {
  const trimmed = title?.trim();
  return trimmed ? trimmed : PAGE_NO_TITLE;
};

const dataLayer = ((globalThis as { dataLayer?: DataLayerEvent[] }).dataLayer ??= []);

let updatePending = false;

const pushPageViewEvent = (ctx: NavigationContext): void => {
  dataLayer.push({
    event: 'page_view',
    page_path: ctx.next.pathname,
    page_title: ctx.title.textContent ?? PAGE_NO_TITLE,
  });
};

const loadError = (url: URL, msg: string = 'load error'): void => {
  toast.error(`failed: ${url.href}`);
  console.error(msg);
};

const applyContent = (ctx: NavigationContext): HTMLElement => {
  const article = document.getElementById('article');

  if (article === null) {
    loadError(ctx.next, 'applyContent: not found article');
    throw new Error('article not found');
  }

  document.title = resolveTitle(ctx.title.textContent);
  setHTML(article, ctx.article.innerHTML);

  return article;
};

const scheduleScroll = (ctx: NavigationContext): void => {
  requestAnimationFrame((): void => {
    const article = document.getElementById('article');

    if (article === null) {
      return;
    }

    if (!ctx.next.hash) {
      article.scrollIntoView({ behavior: 'auto' });
      return;
    }

    const getHeaderFromHash = (hash: string): Element | null => {
      try {
        return article.querySelector(decodeURIComponent(hash));
      } catch {
        throw new Error('Invalid hash value');
      }
    };

    const header = getHeaderFromHash(ctx.next.hash);

    if (header === null) {
      return;
    }
    header.scrollIntoView({ behavior: 'auto' });
  });
};

const applyNavigation = (ctx: NavigationContext, navigationType: string): void => {
  const article = applyContent(ctx);
  article.dispatchEvent(new Event(CONTENT_READY, { bubbles: true }));

  // If it is a transition from a history entry, leave the scroll position to the browser
  if (navigationType === 'traverse') {
    return;
  }

  pushPageViewEvent(ctx);
  scheduleScroll(ctx);
};

const watchController = (sw: ServiceWorkerContainer): void => {
  const checkVersion = (): void => {
    const controller = sw.controller;

    if (!controller) {
      return;
    }

    // A new worker may have claimed this page before navigation.js ran.
    // Prefer a document navigation until this controller confirms a match.
    updatePending = true;

    if (controller.state === 'redundant') {
      return;
    }

    controller.postMessage(VERSION_REQUEST);
  };

  sw.addEventListener('message', (event: MessageEvent) => {
    if (event.source && event.source === sw.controller && event.data?.type === VERSION_RESPONSE) {
      updatePending = event.data.version !== CACHE_VERSION;
    }
  });
  sw.addEventListener('controllerchange', checkVersion);
  checkVersion();
};

const navigateProc = (ev: NavigateEvent): void => {
  if (!ev.canIntercept || ev.downloadRequest !== null) {
    return;
  }

  const next = new URL(ev.destination.url);

  if (navigationState.isSame(next)) {
    return;
  }

  // Let the browser load the new scripts with the next article. Keep the flag
  // until the document is replaced in case the navigation is cancelled.
  if (
    updatePending &&
    ev.navigationType === 'push' &&
    !ev.destination.sameDocument &&
    !ev.hashChange &&
    next.pathname !== navigationState.current.pathname
  ) {
    return;
  }

  ev.intercept({
    async handler(): Promise<void> {
      const ctx = await prepareNavigation(next);

      if (!ctx) {
        loadError(next, 'prepareNavigation: The necessary elements are missing.');
        return;
      }

      const transition = document.startViewTransition(() => {
        applyNavigation(ctx, ev.navigationType);
      });

      try {
        await transition.updateCallbackDone;
        navigationState.commit(next);
      } catch (err) {
        loadError(next, `applyNavigation failed: ${String(err)}`);
      }
    },
    scroll: ev.navigationType === 'traverse' ? 'after-transition' : 'manual',
  });
};

(() => {
  if (navigator.serviceWorker) {
    watchController(navigator.serviceWorker);
  }

  void bootThemeColor();

  navigation.addEventListener('navigate', navigateProc, {
    passive: true,
  });
})();

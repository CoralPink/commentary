import { ROOT_PATH } from './constants.ts';

import { fetchText } from './utils/fetch.ts';
import { setHTML } from './utils/html-sanitizer.ts';

const PAGE_LIST = `${ROOT_PATH}pagelist.html`;

const pagelist = (() => {
  let isPageListLoadSuccess = false;

  return {
    async load(elm: HTMLElement): Promise<void> {
      if (isPageListLoadSuccess) {
        return;
      }

      elm.ariaBusy = 'true';

      try {
        setHTML(elm, await fetchText(PAGE_LIST));
        isPageListLoadSuccess = true;
      } catch (err: unknown) {
        setHTML(elm, 'Sorry!!');
        throw err;
      } finally {
        elm.ariaBusy = 'false';
      }
    },
  };
})();

export default pagelist;

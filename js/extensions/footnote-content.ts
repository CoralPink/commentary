import { setHTML } from '../utils/html-sanitizer.ts';

export const fillFootnotePopup = (pop: HTMLElement, footnote: HTMLElement, close: () => void): void => {
  setHTML(pop, footnote.innerHTML);

  // Only redirect the copied number. The original still links back to the text.
  const link = pop.querySelector<HTMLAnchorElement>('sup > a[href^="#to-ft-"]');
  if (!link) {
    return;
  }

  link.setAttribute('href', `#${footnote.id}`);
  link.setAttribute('aria-label', `脚注${link.textContent.replace(/:$/, '')}の本文へ移動`);
  link.addEventListener('click', close);
};

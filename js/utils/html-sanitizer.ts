const supportsSafeHTML = 'Sanitizer' in globalThis && typeof Element.prototype.setHTML === 'function';
const sanitizer = supportsSafeHTML ? new Sanitizer({}) : null;

type SetHTML = (el: HTMLElement, html: string) => void;

export const setHTML: SetHTML = sanitizer
  ? (el, html) => el.setHTML(html, { sanitizer })
  : (el, html) => el.setHTMLUnsafe(html);

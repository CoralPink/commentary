import { afterEach, expect, it, vi } from 'vitest';

import { initialize } from '@/extensions/footnote.ts';
import { initialize as legacy } from '@/extensions/footnote-legacy.ts';

vi.mock('@/utils/css-loader.ts', () => ({ loadStyleSheet: async () => {} }));
vi.mock('@/utils/html-sanitizer.ts', () => ({
  setHTML: (el: HTMLElement, html: string) => {
    el.innerHTML = html;
  },
}));

afterEach(() => {
  document.body.replaceChildren();
  globalThis.location.hash = '';
  Reflect.deleteProperty(HTMLElement.prototype, 'showPopover');
  Reflect.deleteProperty(HTMLElement.prototype, 'hidePopover');
});

it.each([
  ['popover', initialize],
  ['legacy', legacy],
] as const)('%s links the number to the definition', (_, init) => {
  const hide = vi.fn();
  document.body.innerHTML = `
    <sup class="ft-reference"><button data-href="#ft-2">2</button></sup>
    <aside id="ft-2"><sup><a href="#to-ft-2">2:</a></sup><p><a href="#other">Other</a></p></aside>`;
  const button = document.querySelector('button')!;
  const dispose = init(document.body);
  if (init === initialize) {
    Object.defineProperties(HTMLElement.prototype, {
      showPopover: { configurable: true, value: vi.fn() },
      hidePopover: { configurable: true, value: hide },
    });
  }
  button.click();
  const link = document.querySelector<HTMLAnchorElement>('.ft-pop sup a')!;
  expect(link.getAttribute('href')).toBe('#ft-2');
  expect(document.querySelector('#ft-2 a')?.getAttribute('href')).toBe('#to-ft-2');
  expect(document.querySelector('.ft-pop p a')?.getAttribute('href')).toBe('#other');
  link.click();
  expect(globalThis.location.hash).toBe('#ft-2');
  if (init === initialize) {
    expect(hide).toHaveBeenCalledOnce();
  } else {
    expect(document.querySelector('.ft-pop')).toBeNull();
  }
  dispose();
});

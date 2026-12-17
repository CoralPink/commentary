// @vitest-environment happy-dom

import { afterEach, describe, expect, it, vi } from 'vitest';

import { initialize } from '@/extensions/codeblock.ts';

const createCommandEvent = (command: string, source?: Element): Event =>
  Object.assign(new Event('command'), { command, source });

const createCodeBlock = (): {
  block: HTMLDivElement;
  button: HTMLButtonElement;
  code: HTMLElement;
  result: HTMLSpanElement;
} => {
  const block = document.createElement('div');
  block.className = 'code-block';

  const code = document.createElement('code');
  code.textContent = 'const answer = 42;';
  Object.defineProperty(code, 'innerText', { configurable: true, value: 'const answer = 42;' });

  const button = document.createElement('button');
  const result = document.createElement('span');
  result.className = 'copy-result';
  button.append(result);

  block.append(code, button);
  return { block, button, code, result };
};

describe('codeblock extension', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it('copies code and displays a success message', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });
    const root = document.createElement('div');
    const { block, button, result } = createCodeBlock();
    root.append(block);
    initialize(root);

    block.dispatchEvent(createCommandEvent('--copy', button));
    await Promise.resolve();

    expect(writeText).toHaveBeenCalledOnce();
    expect(writeText).toHaveBeenCalledWith('const answer = 42;');
    expect(result.textContent).toBe('Copied!');
    expect(button.classList.contains('show-result')).toBe(true);
  });

  it('displays a failure message when clipboard writing rejects', async () => {
    const writeText = vi.fn().mockRejectedValue(new Error('clipboard unavailable'));
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });
    const root = document.createElement('div');
    const { block, button, result } = createCodeBlock();
    root.append(block);
    initialize(root);

    block.dispatchEvent(createCommandEvent('--copy', button));
    await Promise.resolve();

    expect(result.textContent).toBe('Failed...');
    expect(button.classList.contains('show-result')).toBe(true);
  });

  it('ignores other commands and aborts its listener when disposed', () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });
    const root = document.createElement('div');
    const { block, button } = createCodeBlock();
    root.append(block);
    const dispose = initialize(root);

    block.dispatchEvent(createCommandEvent('--other', button));
    expect(writeText).not.toHaveBeenCalled();

    dispose();
    block.dispatchEvent(createCommandEvent('--copy', button));
    expect(writeText).not.toHaveBeenCalled();
  });

  it('ignores copy commands without a code element or button source', () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });
    const root = document.createElement('div');
    const block = document.createElement('div');
    block.className = 'code-block';
    root.append(block);
    initialize(root);

    block.dispatchEvent(createCommandEvent('--copy', document.createElement('button')));
    expect(writeText).not.toHaveBeenCalled();

    const { block: populatedBlock } = createCodeBlock();
    root.append(populatedBlock);
    initialize(root);
    populatedBlock.dispatchEvent(createCommandEvent('--copy', document.createElement('div')));
    expect(writeText).not.toHaveBeenCalled();
  });
});

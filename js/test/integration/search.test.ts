import { assert, beforeAll, expect, it } from 'vitest';
import { decodeSearchResult } from '@/search/decode.ts';
import initWasm, { Finder, get_match_sentences } from '@/search/search_core.js';
import type { MarkMatchResult } from '@/search/worker/protocol.ts';
import { wasmResponse } from './wasm.ts';

const body = '😊. Rust 設定 & <example>! End.';

beforeAll(async () => {
  await initWasm({ module_or_path: wasmResponse() });
});

const createFinder = () =>
  new Finder('/root/', ['guide.html#intro'], {
    '0': { id: '0', body, breadcrumbs: 'Manual <Root>' },
  });

const search = (finder: Finder, query: string) => {
  const bytes = finder.search(query);
  assert(bytes.buffer instanceof ArrayBuffer);
  expect(bytes.byteOffset).toBe(0);
  expect(bytes.byteLength).toBe(bytes.buffer.byteLength);
  return decodeSearchResult(bytes.buffer);
};

it('decodes the Wasm result and clears previous HTML for missing and empty queries', () => {
  using finder = createFinder();
  const { header, html } = search(finder, 'Rust');
  expect(header).toBe('1 search result');
  expect(html).toContain('data-label="Manual &lt;Root&gt;"');
  expect(html).toContain('<mark>Rust</mark> 設定 &amp; &lt;example&gt;');
  expect(search(finder, '猫')).toEqual({ header: '0 search results for : 猫', html: '' });
  expect(search(finder, '   ')).toEqual({ header: '', html: '' });
});

it('carries a multi-term query through the result link into sentence highlighting', () => {
  using finder = createFinder();
  const { html } = search(finder, 'Rust 設定');
  const href = /data-href="([^"]+)"/.exec(html)?.[1];
  assert(href);
  const url = new URL(href, 'https://example.org');
  expect(url.pathname).toBe('/root/guide.html');
  expect(url.hash).toBe('#intro');
  const term = url.searchParams.get('mark');
  assert(term);
  expect(term).toBe('rust 設定');

  const result: MarkMatchResult = get_match_sentences(term, body);
  expect(result.hadMatch).toBe(true);
  expect(result.index.map(({ start, end }) => body.slice(start, end))).toEqual(['Rust 設定 & <example>! ']);
});

it('counts repeated terms toward the score but returns the document only once', () => {
  using finder = createFinder();
  const score = (query: string) => {
    const { header, html } = search(finder, query);
    expect(header).toBe('1 search result');
    const value = /data-score="(\d+)"/.exec(html)?.[1];
    assert(value);
    return Number(value);
  };

  const single = score('Rust');
  expect(single).toBeGreaterThan(0);
  expect(score('Rust RUST')).toBe(2 * single);
});

it('requires the eighth term and ignores a missing ninth term', () => {
  const query = 'rust alpha bravo charlie delta echo foxtrot golf';
  using finder = new Finder('/', ['guide.html'], {
    '0': { id: '0', body: query, breadcrumbs: 'Guide' },
  });

  const result = search(finder, query);
  expect(result.header).toBe('1 search result');
  expect(search(finder, query + ' missing')).toEqual(result);
  expect(search(finder, 'rust alpha bravo charlie delta echo foxtrot missing').html).toBe('');
});

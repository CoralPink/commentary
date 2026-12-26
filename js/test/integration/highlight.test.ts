import { beforeAll, expect, it } from 'vitest';
import initWasm, { get_match_sentences } from '@/search/search_core.js';
import type { MarkMatchResult } from '@/search/worker/protocol.ts';
import { wasmResponse } from './wasm.ts';

beforeAll(async () => {
  await initWasm({ module_or_path: wasmResponse() });
});

it('returns UTF-16 ranges that merge adjacent matches and skip unmatched sentences', () => {
  const text = '😊. Rust! Rust🦀! Skip! RUST!';
  const result: MarkMatchResult = get_match_sentences('rust', text);

  expect(result.hadMatch).toBe(true);
  expect(result.index.map(({ start, end }) => text.slice(start, end))).toEqual(['Rust! Rust🦀! ', 'RUST!']);
});

it('returns an empty range list for a missing term', () => {
  expect(get_match_sentences('猫', 'Rust!')).toEqual({ hadMatch: false, index: [] });
});

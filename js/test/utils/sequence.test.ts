import { describe, expect, it } from 'vitest';
import { createSequence, createUUIDSequence } from '@/utils/sequence.ts';

describe('createSequence', () => {
  it('starts at zero and advances past invalidated IDs', () => {
    const sequence = createSequence();
    expect(sequence.current()).toBe(0);
    const first = sequence.next();
    expect(first).toBe(1);
    sequence.invalidate();
    expect(sequence.next()).toBeGreaterThan(first);
    expect(sequence.isCurrent(first)).toBe(false);
  });

  it('tracks the latest ID independently for each sequence', () => {
    const searches = createSequence();
    const requests = createSequence();
    const first = searches.next();
    const latest = searches.next();
    const request = requests.next();

    expect(searches.isCurrent(first)).toBe(false);
    expect(searches.isCurrent(latest)).toBe(true);
    searches.invalidate();
    expect(searches.isCurrent(latest)).toBe(false);
    expect(requests.isCurrent(request)).toBe(true);
  });
});

describe('createUUIDSequence', () => {
  it('issues UUIDs and invalidates previous requests', () => {
    const sequence = createUUIDSequence();
    const initial = sequence.current();
    expect(sequence.isCurrent(initial)).toBe(true);
    const first = sequence.next();
    expect(sequence.isCurrent(initial)).toBe(false);
    const latest = sequence.next();

    expect(sequence.current()).toBe(latest);
    expect(latest).toMatch(/^[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
    expect(sequence.isCurrent(first)).toBe(false);
    expect(sequence.isCurrent(latest)).toBe(true);
    sequence.invalidate();
    expect(sequence.isCurrent(latest)).toBe(false);
    expect(sequence.isCurrent(sequence.current())).toBe(true);
  });
});

describe.each([
  ['numeric', createSequence],
  ['UUID', createUUIDSequence],
] as const)('%s sequence guards', (_, create) => {
  it('invalidates previous checks on guard, next, and invalidate', () => {
    const sequence = create();
    const first = sequence.guard();
    expect(first()).toBe(true);
    const second = sequence.guard();
    expect(first()).toBe(false);
    expect(second()).toBe(true);

    sequence.next();
    expect(second()).toBe(false);
    const third = sequence.guard();
    sequence.invalidate();
    expect(third()).toBe(false);
  });
});

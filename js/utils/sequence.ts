import { getUUID } from './random.ts';

const makeSequence = <T>(initial: T, advance: (value: T) => T) => {
  let current = initial;

  const next = (): T => {
    current = advance(current);
    return current;
  };
  const isCurrent = (id: T): boolean => current === id;

  return {
    current: (): T => current,
    next,
    isCurrent,
    /** Advance once and return a check that stays valid until the next advance. */
    guard: (): (() => boolean) => {
      const id = next();
      return () => isCurrent(id);
    },
    invalidate: (): void => {
      next();
    },
  };
};

export const createSequence = () => makeSequence(0, value => value + 1);

export const createUUIDSequence = () => makeSequence(getUUID(), getUUID);

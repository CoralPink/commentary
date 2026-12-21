import { getUUID, type UUID } from './random.ts';

export const createSequence = () => {
  let current = 0;

  return {
    current: (): number => current,
    next: (): number => ++current,
    isCurrent: (id: number): boolean => current === id,
    invalidate: (): void => {
      current++;
    },
  };
};

export const createUUIDSequence = () => {
  let current = getUUID();

  return {
    current: (): UUID => current,
    next: (): UUID => {
      current = getUUID();
      return current;
    },
    isCurrent: (id: UUID): boolean => current === id,
    invalidate: (): void => {
      current = getUUID();
    },
  };
};

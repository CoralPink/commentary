type Debounced<T> = ((...args: T[]) => void) & { cancel: () => void };

export const debounce = <T>(fn: (...args: T[]) => void, delay: number): Debounced<T> => {
  let timeoutId: ReturnType<typeof setTimeout> | undefined;

  const cancel = (): void => {
    clearTimeout(timeoutId);
    timeoutId = undefined;
  };

  const debounced = (...args: T[]): void => {
    cancel();
    timeoutId = setTimeout(() => {
      timeoutId = undefined;
      fn(...args);
    }, delay);
  };

  return Object.assign(debounced, { cancel });
};

export const throttle = <T>(fn: (...args: T[]) => void, interval: number): ((...args: T[]) => void) => {
  let lastTime = 0;

  return (...args: T[]) => {
    const now = Date.now();

    if (now - lastTime >= interval) {
      fn(...args);
      lastTime = now;
    }
  };
};

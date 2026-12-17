export const writeLocalStorage = (keyName: string, keyValue: string): void => {
  try {
    localStorage.setItem(keyName, keyValue);
  } catch (e) {
    console.error(`ERROR: ${keyName} ${keyValue}`, e);
  }
};

export const readLocalStorage = (keyName: string): string | null => localStorage.getItem(keyName);

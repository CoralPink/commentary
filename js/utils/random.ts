import emulateRandomUUID from './emulate/random-uuid.ts';

declare const ENABLE_UUID_FALLBACK: boolean;

export type UUID = string & { readonly __brand: unique symbol };

// Choose the UUID generator once. Rolldown treats bind() as potentially
// side-effectful, so mark this initializer as pure to let bundles that
// only use numeric sequences drop the entire UUID setup.
const createDebugUUID: () => string = /* @__PURE__ */ (() => {
  const crypto = globalThis.crypto;
  return typeof crypto?.randomUUID === 'function' ? crypto.randomUUID.bind(crypto) : emulateRandomUUID;
})();

export const getUUID = (): UUID => (ENABLE_UUID_FALLBACK ? createDebugUUID() : globalThis.crypto.randomUUID()) as UUID;

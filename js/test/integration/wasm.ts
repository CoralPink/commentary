import wasmUrl from '../../../rs/wasm/pkg/search_core_bg.wasm?url&inline';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();

export const wasmResponse = () => new Response(bytes, { headers: { 'Content-Type': 'application/wasm' } });

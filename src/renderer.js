import init, { Renderer } from '../wasm/chladni.js';
import wasmUrl from '../wasm/chladni_bg.wasm?url';

// Vite serves the module in development. The offline build embeds it and
// forbids fetch, so pass the decoded bytes directly to WebAssembly.
const binary = wasmUrl.startsWith('data:')
  ? Uint8Array.from(atob(wasmUrl.slice(wasmUrl.indexOf(',') + 1)), c => c.charCodeAt(0))
  : wasmUrl;

await init({ module_or_path: binary });

export { Renderer };

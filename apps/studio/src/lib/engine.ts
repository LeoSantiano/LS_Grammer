// The single engine instance shared by the app. Runs in a Web Worker.
import { EngineClient, DEFAULT_CONFIG, type EngineConfig } from '@writiq/engine-wasm';
import wasmUrl from '@writiq/engine-wasm/pkg/writiq_wasm_bg.wasm?url';

let client: EngineClient | null = null;

export function getEngine(config: EngineConfig = DEFAULT_CONFIG): EngineClient {
  if (!client) {
    const worker = new Worker(new URL('@writiq/engine-wasm/worker', import.meta.url), { type: 'module' });
    client = new EngineClient(worker, new URL(wasmUrl, location.href).href, config);
  }
  return client;
}

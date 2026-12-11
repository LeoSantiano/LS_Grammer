/// <reference lib="webworker" />
// Hosts the WebAssembly engine off the main thread so typing never waits for a check.
import init, {
  WritiqEngine, insights, buildPrompt, renderPrompt, cleanOutput, factCheck, diffWords, chunks, engineVersion,
} from '../pkg/writiq_wasm.js';

type Req = { id: number; op: string; args: unknown[] };

let engine: WritiqEngine | null = null;
let ready: Promise<void> | null = null;

function ensure(wasmUrl: string, configJson: string) {
  if (!ready) {
    ready = (async () => {
      await init({ module_or_path: wasmUrl });
      engine = new WritiqEngine(configJson);
      // Warm Harper's rule caches so the first real check is fast.
      engine.check('Writiq warms up its rules here. This sentence is checked once at start-up.');
    })();
  }
  return ready;
}

self.onmessage = async (ev: MessageEvent<Req>) => {
  const { id, op, args } = ev.data;
  try {
    let result: unknown;
    switch (op) {
      case 'init':
        await ensure(args[0] as string, args[1] as string);
        result = engineVersion();
        break;
      case 'setConfig':
        await ready;
        engine!.setConfig(args[0] as string);
        result = true;
        break;
      case 'check':
        await ready;
        result = engine!.check(args[0] as string);
        break;
      case 'rules':
        await ready;
        result = engine!.rules();
        break;
      case 'insights':
        await ready;
        result = insights(args[0] as string);
        break;
      case 'buildPrompt':
        await ready;
        result = buildPrompt(args[0] as string, args[1] as string, args[2] as string);
        break;
      case 'renderPrompt':
        await ready;
        result = renderPrompt(args[0] as string, args[1] as string);
        break;
      case 'cleanOutput':
        await ready;
        result = cleanOutput(args[0] as string, args[1] as string, args[2] as string);
        break;
      case 'factCheck':
        await ready;
        result = factCheck(args[0] as string, args[1] as string, args[2] as string);
        break;
      case 'diffWords':
        await ready;
        result = diffWords(args[0] as string, args[1] as string);
        break;
      case 'chunks':
        await ready;
        result = chunks(args[0] as string, args[1] as number);
        break;
      default:
        throw new Error(`unknown op ${op}`);
    }
    (self as unknown as Worker).postMessage({ id, ok: true, result });
  } catch (e) {
    (self as unknown as Worker).postMessage({ id, ok: false, error: String((e as Error)?.message ?? e) });
  }
};

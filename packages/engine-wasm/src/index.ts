// Promise-based client for the engine worker. Strings returned by the WASM engine are JSON and
// are parsed here, so callers get typed objects.
import type {
  CheckResult, EngineConfig, Insights, RuleDescription, Task, Prompt, FactReport, FactMode, Segment, Chunk, Variety,
} from './types';
export * from './types';

type Pending = { resolve: (v: unknown) => void; reject: (e: Error) => void };

export class EngineClient {
  private worker: Worker;
  private seq = 0;
  private pending = new Map<number, Pending>();
  readonly version: Promise<string>;

  constructor(worker: Worker, wasmUrl: string, config: EngineConfig) {
    this.worker = worker;
    worker.onmessage = (ev) => {
      const { id, ok, result, error } = ev.data;
      const p = this.pending.get(id);
      if (!p) return;
      this.pending.delete(id);
      ok ? p.resolve(result) : p.reject(new Error(error));
    };
    this.version = this.call('init', wasmUrl, JSON.stringify(config)) as Promise<string>;
  }

  private call(op: string, ...args: unknown[]): Promise<unknown> {
    const id = ++this.seq;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.worker.postMessage({ id, op, args });
    });
  }

  async setConfig(config: EngineConfig) { await this.call('setConfig', JSON.stringify(config)); }
  async check(text: string): Promise<CheckResult> { return JSON.parse((await this.call('check', text)) as string); }
  async rules(): Promise<RuleDescription[]> { return JSON.parse((await this.call('rules')) as string); }
  async insights(text: string): Promise<Insights> { return JSON.parse((await this.call('insights', text)) as string); }
  async buildPrompt(task: Task, text: string, variety: Variety): Promise<Prompt> {
    return JSON.parse((await this.call('buildPrompt', JSON.stringify(task), text, variety)) as string);
  }
  async renderPrompt(format: string, prompt: Prompt): Promise<string> {
    return (await this.call('renderPrompt', format, JSON.stringify(prompt))) as string;
  }
  async cleanOutput(task: Task, original: string, raw: string): Promise<string> {
    return (await this.call('cleanOutput', JSON.stringify(task), original, raw)) as string;
  }
  async factCheck(original: string, rewrite: string, mode: FactMode): Promise<FactReport> {
    return JSON.parse((await this.call('factCheck', original, rewrite, mode)) as string);
  }
  async diffWords(a: string, b: string): Promise<Segment[]> { return JSON.parse((await this.call('diffWords', a, b)) as string); }
  async chunks(text: string, max: number): Promise<Chunk[]> { return JSON.parse((await this.call('chunks', text, max)) as string); }

  dispose() { this.worker.terminate(); }
}

/** Rebuild a text from diff segments, taking accepted changes. */
export function applySegments(segments: Segment[], accepted: Set<number>): string {
  return segments.map((s) => (s.kind === 'same' ? s.text : accepted.has(s.id) ? s.new : s.old)).join('');
}

/** Apply a replacement to `text` at UTF-16 offsets. */
export function replaceRange(text: string, start: number, end: number, replacement: string): string {
  return text.slice(0, start) + replacement + text.slice(end);
}

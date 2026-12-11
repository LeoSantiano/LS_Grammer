// Local AI: the optional on-device language model used for rewriting.
//
// The model runs natively in the Windows and Android apps (llama.cpp). The web app checks
// writing fully offline but does not run the model, because browsers can't yet run it fast
// enough on ordinary hardware without special server headers.

import { isTauri, tauriInvoke, tauriListen } from './platform';

export interface ModelInfo {
  id: string;
  name: string;
  summary: string;
  family: string;
  parameters: string;
  sizeBytes: number;
  minRamGb: number;
  license: string;
  licenseUrl: string;
  sourceUrl: string;
  chatFormat: 'chatmlNoThink' | 'chatml' | 'gemma';
  recommended?: boolean;
}

export interface InstalledModel extends ModelInfo {
  installed: boolean;
  downloading?: boolean;
}

export interface AiStatus {
  supported: boolean;
  reason?: string;
  models: InstalledModel[];
  active: string | null;
  ramGb?: number;
  threads?: number;
}

export interface GenerateParams {
  temperature: number;
  topP: number;
  topK: number;
  repeatPenalty: number;
  maxTokens: number;
  stop: string[];
}

export interface DownloadProgress {
  id: string;
  received: number;
  total: number;
  stage: 'downloading' | 'verifying' | 'done' | 'error';
  message?: string;
}

export interface AiBackend {
  status(): Promise<AiStatus>;
  download(id: string, onProgress: (p: DownloadProgress) => void): Promise<void>;
  cancelDownload(id: string): Promise<void>;
  remove(id: string): Promise<void>;
  activate(id: string): Promise<void>;
  generate(prompt: string, params: GenerateParams, onToken: (t: string) => void): Promise<string>;
  stop(): Promise<void>;
}

class WebBackend implements AiBackend {
  async status(): Promise<AiStatus> {
    return {
      supported: false,
      reason: 'Rewriting with local AI runs in the Writiq apps for Windows and Android. Checking works here, fully offline.',
      models: [],
      active: null,
    };
  }
  async download() { throw new Error('Local AI is not available in the browser.'); }
  async cancelDownload() {}
  async remove() {}
  async activate() {}
  async generate(): Promise<string> { throw new Error('Local AI is not available in the browser.'); }
  async stop() {}
}

class TauriBackend implements AiBackend {
  status() { return tauriInvoke<AiStatus>('ai_status'); }
  async download(id: string, onProgress: (p: DownloadProgress) => void) {
    const un = await tauriListen<DownloadProgress>('ai://download', (p) => p.id === id && onProgress(p));
    try {
      await tauriInvoke('ai_download', { id });
    } finally {
      un();
    }
  }
  cancelDownload(id: string) { return tauriInvoke<void>('ai_cancel_download', { id }); }
  remove(id: string) { return tauriInvoke<void>('ai_remove', { id }); }
  activate(id: string) { return tauriInvoke<void>('ai_activate', { id }); }
  async generate(prompt: string, params: GenerateParams, onToken: (t: string) => void) {
    const { Channel } = await import('@tauri-apps/api/core');
    const channel = new Channel<string>();
    channel.onmessage = onToken;
    return tauriInvoke<string>('ai_generate', { prompt, params, onToken: channel });
  }
  stop() { return tauriInvoke<void>('ai_stop'); }
}

/**
 * A deterministic stand-in used only by automated UI tests (`?test-ai`). It "rewrites" by
 * applying a fixed transformation so the review flow can be exercised without a model.
 */
class TestBackend implements AiBackend {
  private stopped = false;
  async status(): Promise<AiStatus> {
    return {
      supported: true,
      models: [{ id: 'test', name: 'Test model', summary: 'For automated tests only', family: 'test', parameters: '0', sizeBytes: 0, minRamGb: 0, license: 'n/a', licenseUrl: '', sourceUrl: '', chatFormat: 'chatml', installed: true }],
      active: 'test',
    };
  }
  async download() {}
  async cancelDownload() {}
  async remove() {}
  async activate() {}
  async generate(prompt: string, _p: GenerateParams, onToken: (t: string) => void) {
    this.stopped = false;
    const text = prompt.split('Text:\n').pop()!.split('<|im_end|>')[0];
    const out = text
      .replace(/\bI am having\b/g, 'I have')
      .replace(/\bI am knowing\b/g, 'I know')
      .replace(/\byou're quick\b/g, 'your quick')
      .replace(/\brecieved\b/g, 'received')
      .replace(/\b12 lakh\b/g, '1.2 million');
    for (const piece of out.match(/.{1,12}/gs) ?? []) {
      if (this.stopped) break;
      onToken(piece);
      await new Promise((r) => setTimeout(r, 5));
    }
    return out;
  }
  async stop() { this.stopped = true; }
}

export const ai: AiBackend = isTauri
  ? new TauriBackend()
  : new URLSearchParams(location.search).has('test-ai')
    ? new TestBackend()
    : new WebBackend();

export function formatBytes(n: number): string {
  if (n >= 1e9) return `${(n / 1e9).toFixed(1)} GB`;
  if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
  return `${Math.round(n / 1e3)} KB`;
}

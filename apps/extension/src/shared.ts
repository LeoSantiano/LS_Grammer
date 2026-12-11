// Settings shared by the popup, the background engine and the content script.
// Stored with chrome.storage.local only: never synced, never uploaded.
import type { EngineConfig, Variety, Audience, Strictness } from '@writiq/engine-wasm/types';
import { DEFAULT_CONFIG } from '@writiq/engine-wasm/types';

export interface ExtSettings {
  variety: Variety;
  audience: Audience;
  strictness: Strictness;
  personalWords: string[];
  disabledRules: string[];
  ignored: string[];
  disabledSites: string[];
  enabled: boolean;
}

export const DEFAULT_SETTINGS: ExtSettings = {
  variety: DEFAULT_CONFIG.variety,
  audience: DEFAULT_CONFIG.audience,
  strictness: DEFAULT_CONFIG.strictness,
  personalWords: [],
  disabledRules: [],
  ignored: [],
  disabledSites: [],
  enabled: true,
};

export async function loadSettings(): Promise<ExtSettings> {
  const { settings } = await chrome.storage.local.get('settings');
  return { ...DEFAULT_SETTINGS, ...(settings ?? {}) };
}

export async function saveSettings(patch: Partial<ExtSettings>): Promise<ExtSettings> {
  const next = { ...(await loadSettings()), ...patch };
  await chrome.storage.local.set({ settings: next });
  return next;
}

export function engineConfig(s: ExtSettings): EngineConfig {
  return {
    ...DEFAULT_CONFIG,
    variety: s.variety,
    audience: s.audience,
    strictness: s.strictness,
    personalWords: s.personalWords,
    disabledRules: s.disabledRules,
  };
}

export type Request =
  | { type: 'check'; text: string }
  | { type: 'status' };

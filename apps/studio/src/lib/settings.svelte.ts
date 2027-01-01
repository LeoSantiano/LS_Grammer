// User settings, persisted locally. Nothing here ever leaves the device.
import { DEFAULT_CONFIG, type EngineConfig } from '@writiq/engine-wasm';

export interface Settings {
  engine: EngineConfig;
  theme: 'system' | 'light' | 'dark';
  editorFont: 'serif' | 'sans';
  textSize: number;
  onboarded: boolean;
  /** Fingerprints of individual suggestions the writer dismissed. */
  ignored: string[];
  /** Selected local model id. */
  aiModel: string | null;
  /** Desktop: shortcut for the fix-anywhere panel. */
  hotkey: string;
  /** Desktop: start minimised to the tray when the computer starts. */
  launchAtLogin: boolean;
  /** Desktop: look for a new stable release at startup. */
  automaticUpdateChecks: boolean;
}

const KEY = 'writiq.settings.v1';

const DEFAULTS: Settings = {
  engine: { ...DEFAULT_CONFIG },
  theme: 'system',
  editorFont: 'serif',
  textSize: 19,
  onboarded: false,
  ignored: [],
  aiModel: null,
  hotkey: 'Ctrl+Alt+W',
  launchAtLogin: false,
  automaticUpdateChecks: true,
};

function load(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return structuredClone(DEFAULTS);
    const parsed = JSON.parse(raw);
    return { ...structuredClone(DEFAULTS), ...parsed, engine: { ...DEFAULT_CONFIG, ...(parsed.engine ?? {}) } };
  } catch {
    return structuredClone(DEFAULTS);
  }
}

export const settings: Settings = $state(load());

export function saveSettings() {
  localStorage.setItem(KEY, JSON.stringify($state.snapshot(settings)));
}

export function resetAll() {
  localStorage.removeItem(KEY);
  localStorage.removeItem('writiq.drafts.v1');
  location.reload();
}

export function applyTheme() {
  const dark =
    settings.theme === 'dark' ||
    (settings.theme === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  document.documentElement.style.setProperty('--text-size', `${settings.textSize}px`);
  document.documentElement.style.setProperty(
    '--font-text',
    settings.editorFont === 'serif'
      ? "'Literata Variable', 'Iowan Old Style', Georgia, serif"
      : "'Atkinson Hyperlegible Next Variable', 'Segoe UI', system-ui, sans-serif",
  );
}

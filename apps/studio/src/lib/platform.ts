// Platform detection and the few capabilities that differ between the web app and the
// desktop (Tauri) app.

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

export async function tauriListen<T>(event: string, cb: (payload: T) => void): Promise<() => void> {
  const { listen } = await import('@tauri-apps/api/event');
  return listen<T>(event, (e) => cb(e.payload));
}

/** Save text to a file: native dialog on desktop, a download in the browser. */
export async function saveTextFile(name: string, text: string) {
  if (isTauri) {
    await tauriInvoke('save_text_file', { suggestedName: name, text });
    return;
  }
  const blob = new Blob([text], { type: 'text/plain;charset=utf-8' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

/** Open a text file chosen by the writer. */
export async function openTextFile(): Promise<{ name: string; text: string } | null> {
  if (isTauri) {
    return tauriInvoke<{ name: string; text: string } | null>('open_text_file');
  }
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.txt,.md,.markdown,text/plain,text/markdown';
    input.onchange = async () => {
      const f = input.files?.[0];
      if (!f) return resolve(null);
      resolve({ name: f.name, text: await f.text() });
    };
    input.click();
  });
}

export async function copyText(text: string) {
  await navigator.clipboard.writeText(text);
}

/** In the desktop app, open web links in the writer's browser instead of inside Writiq. */
export function routeExternalLinks() {
  if (!isTauri) return;
  document.addEventListener('click', (e) => {
    const a = (e.target as HTMLElement | null)?.closest?.('a[href]') as HTMLAnchorElement | null;
    if (!a || !/^https:\/\//.test(a.href)) return;
    e.preventDefault();
    tauriInvoke('open_external', { url: a.href }).catch(() => {});
  });
}

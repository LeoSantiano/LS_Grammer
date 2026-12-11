// Drafts are stored on this device only.
export interface Draft {
  id: string;
  text: string;
  updated: number;
}

const KEY = 'writiq.drafts.v1';

function load(): Draft[] {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}

export const drafts: { list: Draft[]; currentId: string | null } = $state({ list: load(), currentId: null });

let timer: ReturnType<typeof setTimeout> | undefined;
export function persistDrafts() {
  clearTimeout(timer);
  timer = setTimeout(() => localStorage.setItem(KEY, JSON.stringify($state.snapshot(drafts.list))), 300);
}

export function newDraft(text = ''): Draft {
  const d: Draft = { id: crypto.randomUUID(), text, updated: Date.now() };
  drafts.list.unshift(d);
  drafts.currentId = d.id;
  persistDrafts();
  return d;
}

/** The open draft, if any. Safe to call while rendering: it never changes state. */
export function currentDraft(): Draft | null {
  return drafts.list.find((x) => x.id === drafts.currentId) ?? null;
}

/** Make sure a draft is open (creating one if needed) and return it. Call from actions only. */
export function ensureDraft(): Draft {
  let d = currentDraft();
  if (!d) d = drafts.list[0] ?? newDraft();
  drafts.currentId = d.id;
  return d;
}

export function updateDraft(id: string, text: string) {
  const d = drafts.list.find((x) => x.id === id);
  if (!d || d.text === text) return;
  d.text = text;
  d.updated = Date.now();
  persistDrafts();
}

export function deleteDraft(id: string) {
  const i = drafts.list.findIndex((x) => x.id === id);
  if (i >= 0) drafts.list.splice(i, 1);
  if (drafts.currentId === id) drafts.currentId = drafts.list[0]?.id ?? null;
  persistDrafts();
}

export function draftTitle(d: Draft): string {
  const first = d.text.split('\n').find((l) => l.trim().length > 0)?.trim() ?? '';
  const clean = first.replace(/^#+\s*/, '');
  if (!clean) return 'Untitled draft';
  return clean.length > 48 ? clean.slice(0, 47) + '…' : clean;
}

// Writiq in web pages: underlines suggestions in text fields, text areas and rich-text editors,
// shows a card with the fix when the writer clicks an underlined word, and offers grey word
// completions at the caret (Tab accepts).
//
// Pipeline: focus a field → eligible() accepts it → Field reads its text → the background worker
// checks it with the WebAssembly engine on this device → draw() paints underlines, a status chip
// and the card in a shadow-DOM overlay → the writer accepts (an undoable edit) or dismisses.
//
// Privacy: text is only read from the field the writer is typing in, is sent only to Writiq's
// own background worker in this browser, and is never stored. Password, email, number, address and
// payment fields are never read, and fields or sites that opt out are left alone.
import type { CheckResult, Issue } from '@writiq/engine-wasm/types';
import { DEFAULT_SETTINGS, loadSettings, saveSettings, type ExtSettings, type Request } from '../shared';
import { CSS } from './style';
import { TextModel } from './model';
import { caretRect, fieldRects, type PlainField } from './mirror';

const DEBOUNCE_MS = 350;
const PREDICT_MS = 90;
const MIN_CHARS = 3;
const CARD_W = 304;
const KIND: Record<string, string> = { correctness: 'Correctness', clarity: 'Clarity', style: 'Style', audience: 'Audience' };

let settings: ExtSettings = { ...DEFAULT_SETTINGS };
let active: Field | null = null;

// ---- lifecycle --------------------------------------------------------------------------------
// After the extension is reloaded or updated, the previous copy of this script keeps running in
// open tabs with a dead chrome.runtime. The new copy announces itself and the old one tears down,
// so exactly one Writiq runs per page.
const TAKEOVER = 'writiq:takeover';
document.dispatchEvent(new CustomEvent(TAKEOVER));
document.querySelectorAll('writiq-overlay').forEach((stale) => stale.remove());
const life = new AbortController();
function on<T extends EventTarget>(target: T, type: string, fn: (e: any) => void, opts: AddEventListenerOptions = {}) {
  target.addEventListener(type, fn, { ...opts, signal: life.signal });
}
on(document, TAKEOVER, () => teardown());

const alive = () => {
  try {
    return !!chrome.runtime?.id;
  } catch {
    return false;
  }
};

function teardown() {
  if (life.signal.aborted) return;
  deactivate();
  life.abort();
  host.remove();
  try {
    chrome.storage.onChanged.removeListener(onSettingsChanged);
  } catch { /* context already gone */ }
}

async function send<T>(msg: Request): Promise<T> {
  if (!alive()) {
    teardown();
    throw new Error('Writiq was reloaded');
  }
  return chrome.runtime.sendMessage(msg);
}

// ---- overlay ----------------------------------------------------------------------------------
const host = document.createElement('writiq-overlay');
host.style.cssText = 'all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483646;';
const shadow = host.attachShadow({ mode: 'open' });
shadow.innerHTML = `<style>${CSS}</style><div class="layer"></div>`;
const layer = shadow.querySelector('.layer') as HTMLDivElement;

// ---- which fields Writiq reads ----------------------------------------------------------------
const PROSE_INPUTS = new Set(['text', 'search', '']); // email, url, tel, number, password… are not prose
const PRIVATE_AUTOCOMPLETE = /cc-|password|one-time-code|email|username|tel|street|postal|address-line|bday/;

const isPlain = (el: Element): el is PlainField => el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement;

/** Fields Writiq never reads, or that asked not to be checked. */
function eligible(el: Element | null): el is HTMLElement {
  if (!(el instanceof HTMLElement)) return false;
  if (el.closest('[data-writiq="false"],[data-gramm="false"],[data-enable-grammarly="false"]')) return false;
  if (el.getAttribute('aria-hidden') === 'true') return false;
  if (el instanceof HTMLInputElement && !PROSE_INPUTS.has((el.getAttribute('type') ?? '').toLowerCase())) return false;
  if (isPlain(el)) {
    if (el.readOnly || el.disabled || el.getAttribute('spellcheck') === 'false') return false;
    return !PRIVATE_AUTOCOMPLETE.test((el.getAttribute('autocomplete') ?? '').toLowerCase());
  }
  if (el.isContentEditable) {
    const root = editingHost(el);
    if (root.getAttribute('spellcheck') === 'false') return false; // code editors
    return !root.closest('.CodeMirror,.cm-editor,.monaco-editor,.ace_editor');
  }
  return false;
}

function editingHost(el: HTMLElement): HTMLElement {
  let root = el;
  while (root.parentElement?.isContentEditable) root = root.parentElement;
  return root;
}

/** document.activeElement stops at shadow hosts; follow focus into open shadow roots. */
function deepActive(): Element | null {
  let a = document.activeElement;
  while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement;
  return a;
}

// ---- a writing session in one field -----------------------------------------------------------
class Field {
  readonly el: HTMLElement;
  readonly plain: boolean;
  issues: Issue[] = [];
  text = '';
  model: TextModel | null = null;
  busy = false;
  ghost: { text: string; at: number } | null = null;
  badge: HTMLButtonElement;
  private timer: number | undefined;
  private predictTimer: number | undefined;
  private seq = 0;
  private predictSeq = 0;
  private ro: ResizeObserver;

  constructor(el: HTMLElement) {
    this.el = el;
    this.plain = isPlain(el);
    this.badge = document.createElement('button');
    this.badge.className = 'badge';
    this.badge.title = 'Writiq';
    this.badge.addEventListener('mousedown', (e) => e.preventDefault());
    this.badge.addEventListener('click', () => this.openFirst());
    this.ro = new ResizeObserver(() => scheduleDraw());
    this.ro.observe(el);
    el.addEventListener('input', this.onInput);
    el.addEventListener('scroll', scheduleDraw, { passive: true });
    this.schedule(0);
  }

  destroy() {
    clearTimeout(this.timer);
    clearTimeout(this.predictTimer);
    this.el.removeEventListener('input', this.onInput);
    this.el.removeEventListener('scroll', scheduleDraw);
    this.ro.disconnect();
    this.issues = [];
    this.ghost = null;
  }

  private onInput = () => {
    // Drop underlines straight away; the rest come back with the next check.
    this.issues = [];
    this.ghost = null;
    closeCard();
    scheduleDraw();
    this.schedule(DEBOUNCE_MS);
    this.schedulePredict();
  };

  readText(): string {
    if (this.plain) {
      this.model = null;
      return (this.el as PlainField).value;
    }
    this.model = new TextModel(this.el);
    return this.model.text;
  }

  schedule(delay: number) {
    clearTimeout(this.timer);
    this.timer = window.setTimeout(() => this.check(), delay);
  }

  async check(attempt = 0): Promise<void> {
    const seq = ++this.seq;
    const text = this.readText();
    this.text = text;
    if (text.trim().length < MIN_CHARS) {
      this.issues = [];
      scheduleDraw();
      return;
    }
    this.busy = true;
    scheduleDraw();
    let result: (CheckResult & { error?: string }) | undefined;
    try {
      result = await send<CheckResult & { error?: string }>({ type: 'check', text });
    } catch (err) {
      if (!alive()) return teardown();
      // The worker may still be starting (its first message compiles the engine): retry briefly
      // instead of silently showing nothing.
      if (attempt < 2 && seq === this.seq) {
        setTimeout(() => this.check(attempt + 1), 400 * (attempt + 1));
        return;
      }
      console.warn('[Writiq] could not reach the checker:', (err as Error)?.message ?? err);
      return;
    } finally {
      if (seq === this.seq) this.busy = false;
    }
    if (result?.error) console.warn('[Writiq] checker error:', result.error);
    if (!result || result.error || seq !== this.seq || this !== active) return scheduleDraw();
    this.issues = result.issues;
    scheduleDraw();
  }

  caretOffset(): number | null {
    if (this.plain) {
      const t = this.el as PlainField;
      return t.selectionStart !== null && t.selectionStart === t.selectionEnd ? t.selectionStart : null;
    }
    const sel = getSelection();
    if (!sel || !sel.isCollapsed || !sel.anchorNode || !this.model) return null;
    return this.model.offsetOf(sel.anchorNode, sel.anchorOffset);
  }

  // ----- word prediction -----
  private schedulePredict() {
    clearTimeout(this.predictTimer);
    if (!settings.predict) return;
    this.predictTimer = window.setTimeout(() => this.predict(), PREDICT_MS);
  }

  private async predict() {
    const seq = ++this.predictSeq;
    const text = this.readText();
    const at = this.caretOffset();
    if (at === null) return;
    const next = text.charAt(at);
    if (next && next !== '\n') return; // only at the end of a line, so the ghost never covers text
    const m = /([A-Za-z][A-Za-z']*)$/.exec(text.slice(Math.max(0, at - 40), at));
    if (!m || m[1].length < 2) return;
    const prefix = m[1];
    const words = [...new Set(text.match(/[A-Za-z][A-Za-z']{3,}/g) ?? [])].slice(-400);
    let res: { word: string | null } | undefined;
    try {
      res = await send<{ word: string | null }>({ type: 'complete', prefix, words });
    } catch {
      return;
    }
    if (seq !== this.predictSeq || this !== active || !res?.word || this.caretOffset() !== at) return;
    let rest = res.word.slice(prefix.length);
    if (prefix.length > 1 && prefix === prefix.toUpperCase()) rest = rest.toUpperCase();
    if (!rest) return;
    this.ghost = { text: rest, at };
    scheduleDraw();
  }

  acceptGhost(): boolean {
    const g = this.ghost;
    if (!g) return false;
    this.ghost = null;
    this.el.focus();
    if (!document.execCommand('insertText', false, g.text)) {
      if (!this.plain) return false;
      const t = this.el as PlainField;
      t.setRangeText(g.text, g.at, g.at, 'end');
      t.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: g.text }));
    }
    return true;
  }

  ghostRect(): DOMRect | null {
    if (!this.ghost) return null;
    if (this.plain) return caretRect(this.el as PlainField, this.ghost.at, layer);
    const sel = getSelection();
    if (!sel?.rangeCount) return null;
    const r = sel.getRangeAt(0).cloneRange();
    r.collapse(false);
    const rects = r.getClientRects();
    return rects[rects.length - 1] ?? null;
  }

  // ----- suggestions -----
  /** Viewport rectangles covering each issue. */
  rectsAll(): Map<Issue, DOMRect[]> {
    const map = new Map<Issue, DOMRect[]>();
    if (this.plain) {
      const all = fieldRects(this.el as PlainField, this.issues.map((i) => [i.start, i.end]), layer);
      this.issues.forEach((i, k) => map.set(i, all[k] ?? []));
    } else {
      for (const i of this.issues) {
        const range = this.model?.range(i.start, i.end);
        map.set(i, range ? Array.from(range.getClientRects()) : []);
      }
    }
    return map;
  }

  openFirst() {
    const first = [...this.issues].sort((a, b) => a.start - b.start)[0];
    if (first) openCard(this, first);
  }

  apply(issue: Issue, replacement: string) {
    if (this.readText().slice(issue.start, issue.end) !== issue.original) return; // text moved; wait for the next check
    this.el.focus();
    if (this.plain) {
      const t = this.el as PlainField;
      t.setSelectionRange(issue.start, issue.end);
      // insertText keeps the page's undo history and notifies frameworks such as React.
      if (!document.execCommand('insertText', false, replacement)) {
        t.setRangeText(replacement, issue.start, issue.end, 'end');
        t.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertReplacementText', data: replacement }));
      }
    } else {
      const range = this.model?.range(issue.start, issue.end);
      if (!range) return;
      const sel = getSelection()!;
      sel.removeAllRanges();
      sel.addRange(range);
      if (!document.execCommand('insertText', false, replacement)) {
        range.deleteContents();
        range.insertNode(document.createTextNode(replacement));
        this.el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertReplacementText', data: replacement }));
      }
    }
    this.issues = this.issues.filter((i) => i !== issue);
    scheduleDraw();
  }
}

// ---- drawing ----------------------------------------------------------------------------------
let frame = 0;
function scheduleDraw() {
  if (frame) return;
  frame = requestAnimationFrame(() => {
    frame = 0;
    draw();
  });
}

function draw() {
  layer.replaceChildren();
  if (!active) return;
  const f = active;
  const box = f.el.getBoundingClientRect();
  if (box.width === 0 || box.height === 0) return;
  const rects = f.rectsAll();
  for (const issue of f.issues) {
    for (const r of rects.get(issue) ?? []) {
      // Only draw inside the visible part of the field.
      if (r.bottom < box.top + 2 || r.top > box.bottom - 2 || r.width < 1) continue;
      const left = Math.max(r.left, box.left);
      const right = Math.min(r.right, box.right);
      if (right <= left) continue;
      const u = document.createElement('div');
      u.className = `u cat-${issue.category}${openIssue === issue ? ' on' : ''}`;
      u.style.cssText = `left:${left}px;top:${r.bottom - 2}px;width:${right - left}px;`;
      layer.append(u);
    }
  }

  const n = f.issues.length;
  f.badge.textContent = n ? String(n) : '';
  f.badge.className = `badge${f.busy && !n ? ' busy' : n ? '' : ' clear'}`;
  f.badge.setAttribute('aria-label', n ? `Writiq: ${n} suggestion${n === 1 ? '' : 's'}` : f.busy ? 'Writiq: checking' : 'Writiq: no suggestions');
  // Single-line fields: the chip sits inside the right edge, centred; otherwise bottom-right.
  const short = box.height < 44;
  f.badge.style.cssText = short
    ? `left:${box.right - 28}px;top:${box.top + (box.height - 22) / 2}px;`
    : `left:${box.right - 30}px;top:${box.bottom - 30}px;`;
  layer.append(f.badge);

  if (f.ghost && !card) {
    const at = f.ghostRect();
    if (at && at.top >= box.top - 2 && at.bottom <= box.bottom + 2 && at.left <= box.right) {
      const cs = getComputedStyle(f.el);
      const g = document.createElement('div');
      g.className = 'ghost';
      g.style.cssText = `left:${at.left}px;top:${at.top}px;height:${at.height}px;line-height:${at.height}px;font-family:${cs.fontFamily};font-size:${cs.fontSize};font-weight:${cs.fontWeight};font-style:${cs.fontStyle};letter-spacing:${cs.letterSpacing};`;
      const word = document.createElement('span');
      word.textContent = f.ghost.text;
      const k = document.createElement('kbd');
      k.textContent = 'Tab';
      g.append(word, k);
      layer.append(g);
    }
  }

  if (card && openIssue) {
    layer.append(card);
    positionCard(f, openIssue, rects.get(openIssue));
  }
}

// ---- suggestion card --------------------------------------------------------------------------
let card: HTMLDivElement | null = null;
let openIssue: Issue | null = null;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

function closeCard() {
  card?.remove();
  card = null;
  openIssue = null;
}

const CLOSE_ICON = '<svg width="14" height="14" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/></svg>';

function openCard(f: Field, issue: Issue) {
  closeCard();
  openIssue = issue;
  f.ghost = null;
  card = el('div', `card cat-${issue.category}`);
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-label', issue.title);
  card.addEventListener('mousedown', (e) => e.preventDefault()); // keep focus in the field

  const head = el('div', 'head');
  head.append(el('span', 'kind', KIND[issue.category] ?? issue.category), el('strong', '', issue.title));
  const close = el('button', 'x');
  close.innerHTML = CLOSE_ICON;
  close.setAttribute('aria-label', 'Close');
  close.onclick = () => {
    closeCard();
    scheduleDraw();
  };
  head.append(close);
  card.append(head);

  if (issue.replacements.length) {
    const row = el('div', 'change');
    if (issue.original.trim()) row.append(el('span', 'was', issue.original), el('span', 'arrow', '→'));
    for (const r of issue.replacements.slice(0, 3)) {
      const b = el('button', 'rep', r === '' ? 'Remove' : r);
      b.onclick = () => {
        f.apply(issue, r);
        closeCard();
      };
      row.append(b);
    }
    card.append(row);
  }
  card.append(el('p', 'msg', issue.message));

  const actions = el('div', 'actions');
  const ignore = el('button', 'link', 'Ignore');
  ignore.onclick = async () => {
    settings = await saveSettings({ ignored: [...settings.ignored, issue.id] });
    f.issues = f.issues.filter((i) => i.id !== issue.id);
    closeCard();
    scheduleDraw();
  };
  actions.append(ignore);
  if (issue.kind === 'spelling') {
    const add = el('button', 'link', `Add “${issue.original}” to my words`);
    add.onclick = async () => {
      settings = await saveSettings({ personalWords: [...new Set([...settings.personalWords, issue.original])] });
      closeCard();
      f.schedule(50);
    };
    actions.append(add);
  }
  const off = el('button', 'link', 'Pause on this site');
  off.onclick = async () => {
    settings = await saveSettings({ disabledSites: [...new Set([...settings.disabledSites, location.hostname])] });
    closeCard();
    deactivate();
  };
  actions.append(off);
  card.append(actions);
  card.append(el('p', 'foot', 'Checked on this device'));
  layer.append(card);
  positionCard(f, issue);
  scheduleDraw();
}

function positionCard(f: Field, issue: Issue, rects?: DOMRect[]) {
  if (!card) return;
  const r = (rects ?? f.rectsAll().get(issue))?.[0] ?? f.el.getBoundingClientRect();
  const left = Math.min(Math.max(8, r.left - 14), innerWidth - CARD_W - 8);
  const below = r.bottom + 8;
  const h = card.offsetHeight || 170;
  const top = below + h > innerHeight - 8 ? Math.max(8, r.top - h - 8) : below;
  card.style.cssText = `left:${left}px;top:${top}px;width:${CARD_W}px;`;
}

// ---- wiring -----------------------------------------------------------------------------------
function activate(target: HTMLElement) {
  const field = isPlain(target) ? target : editingHost(target);
  if (active?.el === field) return;
  deactivate();
  if (!host.isConnected) document.documentElement.append(host);
  active = new Field(field);
}

function deactivate() {
  active?.destroy();
  active = null;
  closeCard();
  layer.replaceChildren();
}

const enabledHere = () => settings.enabled && !settings.disabledSites.includes(location.hostname);

on(document, 'focusin', (e: FocusEvent) => {
  const t = e.composedPath()[0] as Element;
  if (enabledHere() && eligible(t)) activate(t);
}, { capture: true });

on(document, 'focusout', () => {
  // Keep the overlay while focus moves inside the same field (or to Writiq's card).
  setTimeout(() => {
    if (!active) return;
    const now = deepActive();
    if (now && (now === active.el || active.el.contains(now))) return;
    deactivate();
  }, 150);
}, { capture: true });

// Clicking an underlined word opens its card.
on(document, 'mouseup', (e: MouseEvent) => {
  if (!active || e.composedPath().includes(host) || !e.composedPath().includes(active.el)) return;
  setTimeout(() => {
    const f = active;
    if (!f) return;
    f.ghost = null;
    if (!f.plain) f.readText(); // refresh DOM positions before mapping the caret
    const at = f.caretOffset();
    if (at === null) return;
    const hit = f.issues.find((i) => i.start <= at && at <= i.end);
    if (hit) openCard(f, hit);
    else {
      closeCard();
      scheduleDraw();
    }
  }, 0);
}, { capture: true });

on(document, 'keydown', (e: KeyboardEvent) => {
  const f = active;
  if (!f) return;
  if (e.key === 'Tab' && f.ghost && !e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey) {
    if (f.acceptGhost()) {
      e.preventDefault();
      e.stopPropagation();
    }
    return;
  }
  if (e.key === 'Escape') {
    if (card || f.ghost) e.stopPropagation();
    f.ghost = null;
    closeCard();
    scheduleDraw();
    return;
  }
  if (f.ghost && /^(Arrow|Home|End|Page)/.test(e.key)) {
    f.ghost = null;
    scheduleDraw();
  }
}, { capture: true });

on(window, 'scroll', scheduleDraw, { capture: true, passive: true });
on(window, 'resize', scheduleDraw, { passive: true });

async function onSettingsChanged(changes: Record<string, chrome.storage.StorageChange>, area: string) {
  if (!alive()) return teardown();
  if (area !== 'local' || !changes.settings) return;
  settings = await loadSettings();
  if (!enabledHere()) deactivate();
  else active?.schedule(0);
}
chrome.storage.onChanged.addListener(onSettingsChanged);

loadSettings()
  .then((s) => {
    settings = s;
    const focused = deepActive();
    if (enabledHere() && eligible(focused)) activate(focused);
  })
  .catch(() => { /* keep defaults */ });

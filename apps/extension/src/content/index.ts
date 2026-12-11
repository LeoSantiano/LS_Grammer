// Writiq in web pages: underlines suggestions in text areas and rich-text editors, and shows a
// card with the fix when the writer clicks an underlined word.
//
// Privacy: text is only read from the field the writer is typing in, is sent only to Writiq's
// own background worker in this browser, and is never stored. Password, email, number and
// payment fields are never read, and fields or sites that opt out are left alone.
import type { CheckResult, Issue } from '@writiq/engine-wasm/types';
import { loadSettings, saveSettings, type ExtSettings } from '../shared';
import { CSS } from './style';
import { TextModel } from './model';
import { textareaRects } from './mirror';

const DEBOUNCE_MS = 350;
const MIN_CHARS = 3;

let settings: ExtSettings;
let active: Field | null = null;

const host = document.createElement('writiq-overlay');
host.style.cssText = 'all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483646;';
const shadow = host.attachShadow({ mode: 'open' });
shadow.innerHTML = `<style>${CSS}</style><div class="layer"></div>`;
const layer = shadow.querySelector('.layer') as HTMLDivElement;

function siteKey() {
  return location.hostname;
}

/** Fields Writiq never reads, or that asked not to be checked. */
function eligible(el: Element | null): el is HTMLElement {
  if (!(el instanceof HTMLElement)) return false;
  if (el.closest('[data-writiq="false"],[data-gramm="false"],[data-enable-grammarly="false"]')) return false;
  if (el.getAttribute('aria-hidden') === 'true') return false;
  if (el instanceof HTMLTextAreaElement) {
    if (el.readOnly || el.disabled) return false;
    if (el.getAttribute('spellcheck') === 'false') return false;
    const ac = (el.getAttribute('autocomplete') ?? '').toLowerCase();
    if (/cc-|password|one-time-code/.test(ac)) return false;
    return true;
  }
  if (el.isContentEditable) {
    const root = editingHost(el);
    if (root.getAttribute('spellcheck') === 'false') return false; // code editors
    if (root.closest('.CodeMirror,.cm-editor,.monaco-editor,.ace_editor')) return false;
    return true;
  }
  return false;
}

function editingHost(el: HTMLElement): HTMLElement {
  let root = el;
  while (root.parentElement?.isContentEditable) root = root.parentElement;
  return root;
}

class Field {
  readonly el: HTMLElement;
  readonly isTextarea: boolean;
  issues: Issue[] = [];
  text = '';
  model: TextModel | null = null;
  private timer: number | undefined;
  private seq = 0;
  badge: HTMLButtonElement;
  private ro: ResizeObserver;

  constructor(el: HTMLElement) {
    this.el = el;
    this.isTextarea = el instanceof HTMLTextAreaElement;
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
    this.el.removeEventListener('input', this.onInput);
    this.el.removeEventListener('scroll', scheduleDraw);
    this.ro.disconnect();
    this.issues = [];
  }

  private onInput = () => {
    // Drop underlines that the edit touched straight away; the rest move on the next check.
    this.issues = [];
    closeCard();
    scheduleDraw();
    this.schedule(DEBOUNCE_MS);
  };

  readText(): string {
    if (this.isTextarea) {
      this.model = null;
      return (this.el as HTMLTextAreaElement).value;
    }
    this.model = new TextModel(this.el);
    return this.model.text;
  }

  schedule(delay: number) {
    clearTimeout(this.timer);
    this.timer = window.setTimeout(() => this.check(), delay);
  }

  async check() {
    const seq = ++this.seq;
    const text = this.readText();
    this.text = text;
    if (text.trim().length < MIN_CHARS) {
      this.issues = [];
      scheduleDraw();
      return;
    }
    let result: (CheckResult & { error?: string }) | undefined;
    try {
      result = await chrome.runtime.sendMessage({ type: 'check', text });
    } catch {
      return; // extension reloaded or worker restarting; the next keystroke retries
    }
    if (!result || result.error || seq !== this.seq || this !== active) return;
    this.issues = result.issues;
    scheduleDraw();
  }

  /** Viewport rectangles covering each issue. */
  rectsAll(): Map<Issue, DOMRect[]> {
    const map = new Map<Issue, DOMRect[]>();
    if (this.isTextarea) {
      const all = textareaRects(this.el as HTMLTextAreaElement, this.issues.map((i) => [i.start, i.end]), layer);
      this.issues.forEach((i, k) => map.set(i, all[k] ?? []));
    } else {
      for (const i of this.issues) {
        const range = this.model?.range(i.start, i.end);
        map.set(i, range ? Array.from(range.getClientRects()) : []);
      }
    }
    return map;
  }

  caretOffset(): number | null {
    if (this.isTextarea) {
      const t = this.el as HTMLTextAreaElement;
      return t.selectionStart === t.selectionEnd ? t.selectionStart : null;
    }
    const sel = getSelection();
    if (!sel || !sel.isCollapsed || !sel.anchorNode || !this.model) return null;
    return this.model.offsetOf(sel.anchorNode, sel.anchorOffset);
  }

  openFirst() {
    const first = [...this.issues].sort((a, b) => a.start - b.start)[0];
    if (first) openCard(this, first);
  }

  apply(issue: Issue, replacement: string) {
    const current = this.readText().slice(issue.start, issue.end);
    if (current !== issue.original) return; // text moved since the check; wait for the next one
    this.el.focus();
    if (this.isTextarea) {
      const t = this.el as HTMLTextAreaElement;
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

// ---- drawing --------------------------------------------------------------------------------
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
  f.badge.className = `badge${n ? '' : ' clear'}`;
  f.badge.setAttribute('aria-label', n ? `Writiq: ${n} suggestion${n === 1 ? '' : 's'}` : 'Writiq: no suggestions');
  f.badge.style.cssText = `left:${box.right - 30}px;top:${box.bottom - 30}px;`;
  layer.append(f.badge);
  if (card && openIssue) {
    layer.append(card);
    positionCard(f, openIssue, rects.get(openIssue));
  }
}

// ---- suggestion card ------------------------------------------------------------------------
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

function openCard(f: Field, issue: Issue) {
  closeCard();
  openIssue = issue;
  card = el('div', `card cat-${issue.category}`);
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-label', issue.title);
  card.addEventListener('mousedown', (e) => e.preventDefault()); // keep focus in the field
  const head = el('div', 'head');
  head.append(el('span', 'dot'), el('strong', '', issue.title));
  const close = el('button', 'x', '×');
  close.setAttribute('aria-label', 'Close');
  close.onclick = closeCard;
  head.append(close);
  card.append(head);

  if (issue.replacements.length) {
    const row = el('div', 'reps');
    for (const r of issue.replacements.slice(0, 4)) {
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
    const add = el('button', 'link', `Add “${issue.original}”`);
    add.onclick = async () => {
      settings = await saveSettings({ personalWords: [...new Set([...settings.personalWords, issue.original])] });
      closeCard();
      f.schedule(50);
    };
    actions.append(add);
  }
  const off = el('button', 'link', 'Turn off on this site');
  off.onclick = async () => {
    settings = await saveSettings({ disabledSites: [...new Set([...settings.disabledSites, siteKey()])] });
    closeCard();
    deactivate();
  };
  actions.append(off);
  card.append(actions);
  card.append(el('p', 'foot', 'Checked on this device by Writiq'));
  layer.append(card);
  positionCard(f, issue);
  scheduleDraw();
}

function positionCard(f: Field, issue: Issue, rects?: DOMRect[]) {
  if (!card) return;
  const r = (rects ?? f.rectsAll().get(issue))?.[0] ?? f.el.getBoundingClientRect();
  const w = 300;
  const left = Math.min(Math.max(8, r.left), innerWidth - w - 8);
  const below = r.bottom + 8;
  const h = card.offsetHeight || 160;
  const top = below + h > innerHeight - 8 ? Math.max(8, r.top - h - 8) : below;
  card.style.cssText = `left:${left}px;top:${top}px;width:${w}px;`;
}

// ---- wiring ---------------------------------------------------------------------------------
function activate(target: HTMLElement) {
  const elx = target instanceof HTMLTextAreaElement ? target : editingHost(target);
  if (active?.el === elx) return;
  deactivate();
  if (!host.isConnected) document.documentElement.append(host);
  active = new Field(elx);
}

function deactivate() {
  active?.destroy();
  active = null;
  closeCard();
  layer.replaceChildren();
}

function enabledHere() {
  return settings.enabled && !settings.disabledSites.includes(siteKey());
}

document.addEventListener(
  'focusin',
  (e) => {
    const t = e.composedPath()[0] as Element;
    if (!enabledHere()) return;
    if (eligible(t)) activate(t as HTMLElement);
  },
  true,
);

document.addEventListener(
  'focusout',
  () => {
    // Keep the overlay while focus moves inside the same field (or to our card).
    setTimeout(() => {
      if (!active) return;
      const now = document.activeElement;
      if (now && (now === active.el || active.el.contains(now))) return;
      deactivate();
    }, 150);
  },
  true,
);

// Clicking an underlined word opens its card.
document.addEventListener(
  'mouseup',
  (e) => {
    if (!active || e.composedPath().includes(host)) return; // clicks on Writiq's own card or badge
    if (!e.composedPath().includes(active.el)) return;
    setTimeout(() => {
      const f = active;
      if (!f) return;
      const at = f.caretOffset();
      if (at === null) return;
      const hit = f.issues.find((i) => i.start <= at && at <= i.end);
      if (hit) openCard(f, hit);
      else closeCard();
    }, 0);
  },
  true,
);

document.addEventListener(
  'keydown',
  (e) => {
    if (e.key === 'Escape' && card) {
      closeCard();
      scheduleDraw();
    }
  },
  true,
);

addEventListener('scroll', scheduleDraw, { capture: true, passive: true });
addEventListener('resize', scheduleDraw, { passive: true });

chrome.storage.onChanged.addListener(async (changes, area) => {
  if (area !== 'local' || !changes.settings) return;
  settings = await loadSettings();
  if (!enabledHere()) deactivate();
  else active?.schedule(0);
});

loadSettings().then((s) => {
  settings = s;
  const focused = document.activeElement;
  if (enabledHere() && eligible(focused)) activate(focused);
});

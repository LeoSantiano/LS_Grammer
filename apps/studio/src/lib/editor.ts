// CodeMirror 6 set up as a calm prose editor, with Writiq's suggestion underlines.
import { EditorState, StateEffect, StateField, RangeSetBuilder, type Extension } from '@codemirror/state';
import {
  EditorView, Decoration, type DecorationSet, keymap, placeholder as cmPlaceholder,
} from '@codemirror/view';
import { history, historyKeymap, defaultKeymap, indentWithTab } from '@codemirror/commands';
import type { Issue } from '@writiq/engine-wasm';

export const setIssues = StateEffect.define<{ issues: Issue[]; activeId: string | null }>();

interface IssueState {
  issues: Issue[];
  activeId: string | null;
  decorations: DecorationSet;
}

function build(issues: Issue[], activeId: string | null, docLength: number): DecorationSet {
  const b = new RangeSetBuilder<Decoration>();
  const sorted = [...issues].sort((a, c) => a.start - c.start || a.end - c.end);
  for (const i of sorted) {
    if (i.end > docLength || i.start >= i.end) continue;
    const sentence = i.rule === 'writiq.LongSentence';
    b.add(
      i.start,
      i.end,
      Decoration.mark({
        class: `wq-issue cat-${i.category}${sentence ? ' wq-sentence' : ''}${i.id === activeId ? ' is-active' : ''}`,
        attributes: { 'data-issue': i.id, 'data-start': String(i.start) },
      }),
    );
  }
  return b.finish();
}

export const issueField = StateField.define<IssueState>({
  create: () => ({ issues: [], activeId: null, decorations: Decoration.none }),
  update(value, tr) {
    let next = value;
    if (tr.docChanged) {
      // Keep underlines attached to their words while the writer types; drop ones that were edited.
      const mapped: Issue[] = [];
      for (const i of value.issues) {
        const touched = tr.changes.touchesRange(i.start, i.end);
        if (touched) continue;
        const start = tr.changes.mapPos(i.start, 1);
        const end = tr.changes.mapPos(i.end, -1);
        if (end > start) mapped.push({ ...i, start, end });
      }
      next = { ...value, issues: mapped, decorations: build(mapped, value.activeId, tr.newDoc.length) };
    }
    for (const e of tr.effects) {
      if (e.is(setIssues)) {
        next = {
          issues: e.value.issues,
          activeId: e.value.activeId,
          decorations: build(e.value.issues, e.value.activeId, tr.newDoc.length),
        };
      }
    }
    return next;
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.decorations),
});

export interface EditorCallbacks {
  onChange: (text: string) => void;
  onIssueClick: (id: string) => void;
  onSelection: (from: number, to: number) => void;
  placeholder?: string;
  extra?: Extension[];
}

export function createEditor(parent: HTMLElement, doc: string, cb: EditorCallbacks): EditorView {
  const state = EditorState.create({
    doc,
    extensions: [
      history(),
      keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
      EditorView.lineWrapping,
      EditorView.contentAttributes.of({ spellcheck: 'false', autocorrect: 'off', autocapitalize: 'sentences', 'aria-label': 'Your writing' }),
      cmPlaceholder(cb.placeholder ?? 'Start writing, or paste something to check…'),
      issueField,
      EditorView.updateListener.of((u) => {
        if (u.docChanged) cb.onChange(u.state.doc.toString());
        if (u.selectionSet) {
          const r = u.state.selection.main;
          cb.onSelection(r.from, r.to);
        }
      }),
      EditorView.domEventHandlers({
        click(ev) {
          const el = (ev.target as HTMLElement).closest('[data-issue]') as HTMLElement | null;
          if (el?.dataset.issue) cb.onIssueClick(el.dataset.issue);
          return false;
        },
      }),
      ...(cb.extra ?? []),
    ],
  });
  return new EditorView({ state, parent });
}

export function showIssues(view: EditorView, issues: Issue[], activeId: string | null) {
  view.dispatch({ effects: setIssues.of({ issues, activeId }) });
}

/** Replace a range and keep the edit in the undo history. */
export function replaceInEditor(view: EditorView, from: number, to: number, insert: string) {
  view.dispatch({ changes: { from, to, insert }, userEvent: 'input.writiq' });
}

export function setEditorText(view: EditorView, text: string) {
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
}

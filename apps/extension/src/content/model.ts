// Maps the text of a rich-text editor (contenteditable) to DOM positions and back, so engine
// offsets can be underlined and replaced precisely.

const BLOCK = new Set([
  'ADDRESS', 'ARTICLE', 'ASIDE', 'BLOCKQUOTE', 'DD', 'DIV', 'DL', 'DT', 'FIGCAPTION', 'FIGURE', 'FOOTER',
  'H1', 'H2', 'H3', 'H4', 'H5', 'H6', 'HEADER', 'HR', 'LI', 'MAIN', 'NAV', 'OL', 'P', 'PRE', 'SECTION',
  'TABLE', 'TBODY', 'TD', 'TFOOT', 'TH', 'THEAD', 'TR', 'UL',
]);
const SKIP = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE', 'SVG', 'MATH', 'IMG', 'VIDEO', 'AUDIO', 'CANVAS']);

interface Seg {
  node: Text;
  start: number;
}

export class TextModel {
  text = '';
  private segs: Seg[] = [];

  constructor(root: HTMLElement) {
    this.walk(root);
  }

  private newline() {
    if (this.text.length && !this.text.endsWith('\n')) this.text += '\n';
  }

  private walk(node: Node) {
    for (let c = node.firstChild; c; c = c.nextSibling) {
      if (c.nodeType === Node.TEXT_NODE) {
        const t = c as Text;
        this.segs.push({ node: t, start: this.text.length });
        // Same length: no-break spaces become spaces so words split normally.
        this.text += t.data.replace(/ /g, ' ');
      } else if (c.nodeType === Node.ELEMENT_NODE) {
        const e = c as Element;
        if (SKIP.has(e.tagName)) continue;
        if (e.tagName === 'BR') {
          this.text += '\n';
          continue;
        }
        const block = BLOCK.has(e.tagName);
        if (block) this.newline();
        this.walk(e);
        if (block) this.newline();
      }
    }
  }

  private segAt(offset: number, preferNext: boolean): Seg | null {
    let lo = 0;
    let hi = this.segs.length - 1;
    let found = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (this.segs[mid].start <= offset) {
        found = mid;
        lo = mid + 1;
      } else hi = mid - 1;
    }
    if (found < 0) return null;
    let s = this.segs[found];
    // At a boundary between two text nodes, a range start belongs to the next node.
    if (preferNext && offset === s.start + s.node.length && this.segs[found + 1]?.start === offset) s = this.segs[found + 1];
    if (offset > s.start + s.node.length) return null; // inside a virtual newline
    return s;
  }

  range(start: number, end: number): Range | null {
    const a = this.segAt(start, true);
    const b = this.segAt(end, false);
    if (!a || !b || !a.node.isConnected || !b.node.isConnected) return null;
    const r = document.createRange();
    try {
      r.setStart(a.node, start - a.start);
      r.setEnd(b.node, end - b.start);
    } catch {
      return null;
    }
    return r;
  }

  offsetOf(node: Node, offset: number): number | null {
    if (node.nodeType === Node.TEXT_NODE) {
      const s = this.segs.find((x) => x.node === node);
      return s ? s.start + offset : null;
    }
    // A position between child nodes: use the start of the next text inside.
    const child = node.childNodes[offset] ?? null;
    if (!child) return null;
    const walker = document.createTreeWalker(child, NodeFilter.SHOW_TEXT);
    const first = child.nodeType === Node.TEXT_NODE ? child : walker.nextNode();
    const s = first ? this.segs.find((x) => x.node === first) : null;
    return s ? s.start : null;
  }
}

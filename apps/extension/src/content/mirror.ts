// Finds where characters of a <textarea> are drawn, using an invisible copy of the textarea
// laid out with the same font, size and wrapping.

const COPY = [
  'boxSizing', 'width', 'height', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft',
  'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth', 'fontFamily', 'fontSize',
  'fontWeight', 'fontStyle', 'fontVariant', 'fontStretch', 'letterSpacing', 'wordSpacing', 'lineHeight',
  'textTransform', 'textIndent', 'tabSize', 'direction', 'textAlign', 'wordBreak', 'hyphens',
] as const;

let mirror: HTMLDivElement | null = null;

/** Viewport rectangles for each [start, end) range of the textarea's text. */
export function textareaRects(t: HTMLTextAreaElement, ranges: [number, number][], container: HTMLElement): DOMRect[][] {
  if (!ranges.length) return [];
  if (!mirror) {
    mirror = document.createElement('div');
    mirror.setAttribute('aria-hidden', 'true');
  }
  if (mirror.parentNode !== container) container.append(mirror);
  const cs = getComputedStyle(t);
  const box = t.getBoundingClientRect();
  const st = mirror.style;
  for (const p of COPY) st[p] = cs[p];
  st.position = 'absolute';
  st.left = `${box.left}px`;
  st.top = `${box.top}px`;
  st.visibility = 'hidden';
  st.whiteSpace = 'pre-wrap';
  st.overflowWrap = 'break-word';
  st.borderStyle = 'solid';
  st.borderColor = 'transparent';
  st.overflowX = 'hidden';
  st.overflowY = t.scrollHeight > t.clientHeight ? 'scroll' : 'hidden';

  const text = t.value;
  const cuts = [...new Set(ranges.flat().concat([0, text.length]))].filter((n) => n >= 0 && n <= text.length).sort((a, b) => a - b);
  mirror.replaceChildren();
  const pieces: { a: number; b: number; span: HTMLSpanElement }[] = [];
  for (let k = 0; k + 1 < cuts.length; k++) {
    const span = document.createElement('span');
    span.textContent = text.slice(cuts[k], cuts[k + 1]);
    mirror.append(span);
    pieces.push({ a: cuts[k], b: cuts[k + 1], span });
  }
  mirror.append('​'); // keeps a trailing empty line measurable
  mirror.scrollTop = t.scrollTop;
  mirror.scrollLeft = t.scrollLeft;

  return ranges.map(([start, end]) =>
    pieces.filter((p) => p.a >= start && p.b <= end && p.b > p.a).flatMap((p) => Array.from(p.span.getClientRects())),
  );
}

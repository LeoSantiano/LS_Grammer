// Finds where characters of a <textarea> or text <input> are drawn, using an invisible copy of
// the field laid out with the same font, size and wrapping.

const COPY = [
  'boxSizing', 'width', 'height', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft',
  'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth', 'fontFamily', 'fontSize',
  'fontWeight', 'fontStyle', 'fontVariant', 'fontStretch', 'letterSpacing', 'wordSpacing', 'lineHeight',
  'textTransform', 'textIndent', 'tabSize', 'direction', 'textAlign', 'wordBreak', 'hyphens',
] as const;

export type PlainField = HTMLTextAreaElement | HTMLInputElement;

let mirror: HTMLDivElement | null = null;

interface Piece { a: number; b: number; span: HTMLSpanElement }

/** Lays the field's value out in the hidden copy, cut at the given offsets. With `caret`, also
 * places an empty marker there so the caret position can be measured. */
function layout(t: PlainField, cuts: number[], container: HTMLElement, caret: number | null = null) {
  if (!mirror) {
    mirror = document.createElement('div');
    mirror.setAttribute('aria-hidden', 'true');
  }
  if (mirror.parentNode !== container) container.append(mirror);
  const cs = getComputedStyle(t);
  const box = t.getBoundingClientRect();
  const single = t instanceof HTMLInputElement;
  const st = mirror.style;
  for (const p of COPY) st[p] = cs[p];
  st.position = 'absolute';
  st.left = `${box.left}px`;
  st.top = `${box.top}px`;
  st.visibility = 'hidden';
  st.whiteSpace = single ? 'pre' : 'pre-wrap';
  st.overflowWrap = single ? 'normal' : 'break-word';
  st.borderStyle = 'solid';
  st.borderColor = 'transparent';
  st.overflowX = 'hidden';
  st.overflowY = !single && t.scrollHeight > t.clientHeight ? 'scroll' : 'hidden';
  if (single) {
    // An input centres its one line vertically; a line box as tall as the content box does the same.
    const inner = t.clientHeight - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom);
    st.lineHeight = `${Math.max(inner, 1)}px`;
  }

  const text = t.value;
  const points = [...new Set(cuts.concat([0, text.length]))].filter((n) => n >= 0 && n <= text.length).sort((a, b) => a - b);
  mirror.replaceChildren();
  const pieces: Piece[] = [];
  let marker: HTMLSpanElement | null = null;
  const addMarker = () => {
    marker = document.createElement('span');
    marker.textContent = '​';
    mirror!.append(marker);
  };
  for (let k = 0; k + 1 < points.length; k++) {
    if (caret === points[k] && !marker) addMarker();
    const span = document.createElement('span');
    span.textContent = text.slice(points[k], points[k + 1]);
    mirror.append(span);
    pieces.push({ a: points[k], b: points[k + 1], span });
  }
  if (caret !== null && !marker) addMarker(); // caret at the very end
  mirror.append('​'); // keeps a trailing empty line measurable
  mirror.scrollTop = t.scrollTop;
  mirror.scrollLeft = t.scrollLeft;
  return { pieces, marker: marker as HTMLSpanElement | null };
}

/** Viewport rectangles for each [start, end) range of the field's text. */
export function fieldRects(t: PlainField, ranges: [number, number][], container: HTMLElement): DOMRect[][] {
  if (!ranges.length) return [];
  const { pieces } = layout(t, ranges.flat(), container);
  return ranges.map(([start, end]) =>
    pieces.filter((p) => p.a >= start && p.b <= end && p.b > p.a).flatMap((p) => Array.from(p.span.getClientRects())),
  );
}

/** Where the caret at `offset` is drawn. */
export function caretRect(t: PlainField, offset: number, container: HTMLElement): DOMRect | null {
  return layout(t, [offset], container, offset).marker?.getBoundingClientRect() ?? null;
}

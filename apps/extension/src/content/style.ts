// Styles for the overlay, inside a shadow root so page styles can't change it. Colours, type and
// radii come from the shared Writiq tokens (packages/design), on :host, following the system theme.
import TOKENS from '@writiq/design/tokens-host.css?raw';

export const CSS = `${TOKENS}
:host { all: initial; }
.layer {
  position: fixed; inset: 0; pointer-events: none;
  font: 400 var(--type-sm)/1.45 var(--font-ui); color: var(--ink);
  -webkit-font-smoothing: antialiased;
}
.cat-correctness { --c: var(--correctness); --w: var(--correctness-wash); }
.cat-clarity { --c: var(--clarity); --w: var(--clarity-wash); }
.cat-style { --c: var(--style); --w: var(--style-wash); }
.cat-audience { --c: var(--audience); --w: var(--audience-wash); }

/* Marks in the text: solid for mistakes, dotted for style, dashed for audience, so colour is never
   the only cue. */
.u { position: absolute; height: 2px; background: var(--c); border-radius: 1px; }
.u.cat-style { background: repeating-linear-gradient(90deg, var(--c) 0 2px, transparent 2px 4px); }
.u.cat-audience { background: repeating-linear-gradient(90deg, var(--c) 0 5px, transparent 5px 8px); }
.u.on { height: 3px; }

/* Ghost completion at the caret. */
.ghost {
  position: absolute; white-space: pre; color: var(--ink3); opacity: 0.9;
  display: flex; align-items: center; gap: 6px;
}
.ghost kbd {
  font: 600 10px/1 var(--font-ui); color: var(--ink2); background: var(--surface2);
  border: 1px solid var(--line); border-radius: var(--radius-xs); padding: 2px 4px;
}

/* The field's status chip: a count when there's something to look at, the brand tick when clear. */
.badge {
  position: absolute; pointer-events: auto; box-sizing: border-box;
  min-width: 22px; height: 22px; padding: 0 6px; border-radius: var(--radius-pill); border: 0;
  background: var(--brand); color: var(--on-brand);
  font: 700 12px/22px var(--font-ui); text-align: center; cursor: pointer;
  box-shadow: 0 1px 2px rgba(0,0,0,.18), 0 0 0 2px var(--surface);
  transition: transform var(--motion-fast) var(--motion-ease);
}
.badge:hover { transform: scale(1.06); }
.badge.clear { background: var(--surface); box-shadow: 0 1px 3px rgba(0,0,0,.18), 0 0 0 1px var(--line); }
.badge.clear::before {
  content: ''; position: absolute; inset: 0; margin: auto; width: 12px; height: 12px;
  background: var(--brand);
  -webkit-mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='M5 12.5l4.5 4.5L19 7.5' fill='none' stroke='%23000' stroke-width='3.2' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E") center/contain no-repeat;
          mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='M5 12.5l4.5 4.5L19 7.5' fill='none' stroke='%23000' stroke-width='3.2' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E") center/contain no-repeat;
}
.badge.busy { background: var(--surface); box-shadow: 0 1px 3px rgba(0,0,0,.18), 0 0 0 1px var(--line); }
.badge.busy::before {
  content: ''; position: absolute; inset: 0; margin: auto; width: 10px; height: 10px; border-radius: 50%;
  border: 2px solid var(--line-strong); border-top-color: var(--brand); animation: spin 0.8s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
@media (prefers-reduced-motion: reduce) { .badge, .card { transition: none; animation: none; } .badge.busy::before { animation-duration: 2.4s; } }

.badge:focus-visible, .card button:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }

/* The suggestion card: title, the fix as a large chip, one-line reason, quiet actions. */
.card {
  position: absolute; pointer-events: auto; box-sizing: border-box;
  background: var(--raised); color: var(--ink); border-radius: var(--radius-lg);
  padding: 12px 14px 10px; box-shadow: var(--shadow-pop);
  animation: rise var(--motion-base) var(--motion-ease);
}
@keyframes rise { from { opacity: 0; transform: translateY(4px); } }
.head { display: flex; align-items: center; gap: 8px; }
.head strong { flex: 1; font-weight: 700; font-size: var(--type-sm); }
.kind {
  font: 700 10.5px/1 var(--font-ui); letter-spacing: .04em; text-transform: uppercase;
  color: var(--c); background: var(--w); padding: 4px 6px; border-radius: var(--radius-xs);
}
.x {
  border: 0; background: none; width: 24px; height: 24px; border-radius: var(--radius-sm);
  color: var(--ink3); cursor: pointer; padding: 0; display: grid; place-items: center;
}
.x:hover { background: var(--surface2); color: var(--ink); }
.change { margin: 10px 0 2px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
.was { font: 400 15px/1.3 var(--font-text); color: var(--ink3); text-decoration: line-through; text-decoration-color: var(--c); }
.arrow { color: var(--ink3); font-size: 13px; }
.rep {
  border: 0; background: var(--w); color: var(--c);
  font: 600 15px/1.3 var(--font-text); padding: 5px 10px; border-radius: var(--radius-sm); cursor: pointer;
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 30%, transparent);
  transition: box-shadow var(--motion-fast) var(--motion-ease);
}
.rep:hover { box-shadow: inset 0 0 0 2px var(--c); }
.msg { margin: 8px 0 10px; color: var(--ink2); font-size: var(--type-sm); }
.actions { display: flex; flex-wrap: wrap; gap: 2px; margin: 0 -6px; border-top: 1px solid var(--line); padding-top: 6px; }
.link {
  border: 0; background: none; color: var(--ink2); font: 600 12.5px var(--font-ui);
  padding: 5px 6px; border-radius: var(--radius-xs); cursor: pointer;
}
.link:hover { background: var(--surface2); color: var(--ink); }
.foot { display: flex; align-items: center; gap: 6px; margin: 6px 0 0; font-size: 11px; color: var(--ink3); }
.foot::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: var(--accent); }
`;

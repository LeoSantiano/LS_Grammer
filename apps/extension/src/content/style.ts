// Styles for the overlay, inside a shadow root so page styles can't change it.
export const CSS = `
:host { all: initial; }
.layer { position: fixed; inset: 0; pointer-events: none; font: 14px/1.45 'Segoe UI', system-ui, sans-serif; color: #1b1e33; }
.cat-correctness { --c: #d23d31; --w: #fbe9e7; }
.cat-clarity { --c: #0b8379; --w: #e2f4f2; }
.cat-style { --c: #86399c; --w: #f4e8f7; }
.cat-audience { --c: #c07408; --w: #fcf1dc; }
.u { position: absolute; height: 2px; background: var(--c); border-radius: 1px; opacity: 0.9; }
.u.cat-style { background: repeating-linear-gradient(90deg, var(--c) 0 2px, transparent 2px 4px); }
.u.cat-audience { background: repeating-linear-gradient(90deg, var(--c) 0 5px, transparent 5px 8px); }
.u.on { height: 3px; opacity: 1; }
.badge {
  position: absolute; pointer-events: auto; width: 22px; height: 22px; border-radius: 7px; border: 0;
  background: #2e3592; color: #fff; font: 700 12px/22px 'Segoe UI', system-ui, sans-serif; text-align: center;
  cursor: pointer; box-shadow: 0 2px 8px rgba(27, 30, 51, 0.3); padding: 0;
}
.badge.clear { background: #2e3592 url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='M6 12.5l4 4 8-9' fill='none' stroke='%23f2a32c' stroke-width='3' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E") center/14px no-repeat; }
.badge:focus-visible, .card button:focus-visible { outline: 2px solid #f2a32c; outline-offset: 2px; }
.card {
  position: absolute; pointer-events: auto; background: #fff; border-radius: 12px; padding: 10px 12px 8px;
  box-shadow: 0 18px 40px -16px rgba(27, 30, 51, 0.45), 0 0 0 1px #dfe2ec; border-left: 3px solid var(--c);
}
.head { display: flex; align-items: center; gap: 8px; }
.head strong { flex: 1; font-weight: 700; }
.dot { width: 8px; height: 8px; border-radius: 50%; background: var(--c); }
.x { border: 0; background: none; font-size: 18px; line-height: 1; color: #7a7f99; cursor: pointer; padding: 2px 4px; border-radius: 6px; }
.reps { display: flex; flex-wrap: wrap; gap: 6px; margin: 8px 0 4px; }
.rep { border: 0; background: var(--w); color: #1b1e33; font: 600 15px/1.3 Georgia, serif; padding: 4px 10px; border-radius: 7px; cursor: pointer; box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 35%, transparent); }
.rep:hover { box-shadow: inset 0 0 0 2px var(--c); }
.msg { margin: 6px 0; color: #4a4f6a; }
.actions { display: flex; flex-wrap: wrap; gap: 4px 12px; }
.link { border: 0; background: none; color: #4a4f6a; font: 600 13px 'Segoe UI', system-ui, sans-serif; padding: 2px 0; cursor: pointer; }
.link:hover { color: #2e3592; text-decoration: underline; }
.foot { margin: 6px 0 0; font-size: 11px; color: #7a7f99; }
@media (prefers-color-scheme: dark) {
  .layer { color: #e8e9f5; }
  .card { background: #1c1f3a; box-shadow: 0 18px 40px -16px rgba(0,0,0,.6), 0 0 0 1px #2a2e52; }
  .rep { color: #e8e9f5; background: color-mix(in srgb, var(--c) 22%, #1c1f3a); }
  .msg, .link { color: #b9bcd6; }
}
`;

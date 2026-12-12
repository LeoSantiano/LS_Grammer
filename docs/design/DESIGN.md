# Writiq design system

One system for the web app, the Windows app, the browser extension, the Android app and the
Writiq keyboard. Source of truth: [`packages/design/tokens.mjs`](../../packages/design/tokens.mjs).
`node scripts/build-tokens.mjs` writes:

| Output | Used by |
| --- | --- |
| `packages/design/generated/tokens.css` | Studio (web and Windows), extension popup |
| `packages/design/generated/tokens-host.css` | Extension overlay (inside its shadow root) |
| `apps/android/app/src/main/java/app/writiq/ui/Tokens.kt` | Android app and keyboard |

The script also checks every text/background pair listed in `contrastChecks` against WCAG 2.2 and
refuses to write anything if one fails. `--check` only verifies (for CI).

## Brand artwork

`packages/design/brand/` holds the approved files exactly as supplied (stored as binary in git, so
no line-ending conversion touches them): master, wordmark and symbol in colour, flat, mono and
reverse; SVG, PDF and PNG; app icons 16–512 px; the brand sheet. All 33 files are
  checked byte-for-byte against the originals supplied.

Rules applied everywhere:

- Use the files; never redraw, recolour, stretch or re-letter them. Raster sizes are made only
  by proportional downscaling or by centring the unmodified art on a plain canvas (launcher and
  maskable icons). Scripts: `tools/browser-rig/render-icons.mjs` and
  `tools/browser-rig/render-scaled.mjs`.
- Colour variant on light surfaces, reverse variant on dark ones (Studio's `Logo.svelte`, the
  extension popup's `<picture>`, Android's `Mark`/`Wordmark`).
- The symbol never sits on a coloured tile; Android's onboarding header uses brand graphite with
  the reversed wordmark.

## Colour

Brand: Primary Green `#0F6B4B`, Accent Green `#22C06B`, Dark Graphite `#1F2933`.

| Role | Light | Dark | Notes |
| --- | --- | --- | --- |
| `bg` | `#F3F5F4` | `#0E1215` | App canvas |
| `surface` | `#FFFFFF` | `#151A1E` | Sheets, popups |
| `surface2` | `#EEF2F0` | `#1C2227` | Hover, wells, segmented tracks |
| `raised` | `#FFFFFF` | `#1F262C` | Floating cards (with shadow) |
| `ink` / `ink2` / `ink3` | `#1F2933` / `#46525C` / `#65717B` | `#E6EBE9` / `#AEB8B4` / `#8D9894` | Text, secondary, hints; all ≥ 4.5:1 |
| `brand` | `#0F6B4B` | `#22C06B` | Primary actions, switches, selected state |
| `brandText` | `#0F6B4B` | `#4ED68C` | Brand-coloured text and links |
| `accent` | `#22C06B` | `#22C06B` | Marks only (status dots); never body text on white |
| `correctness` | `#C2372C` | `#FF7D6E` | Solid underline |
| `clarity` | `#235FC4` | `#80AAFF` | Solid underline |
| `style` | `#7A40C2` | `#C49DFF` | Dotted underline |
| `audience` | `#985C00` | `#F0B24E` | Dashed underline |

Neutrals carry a faint green cast so greys never look blue beside the logo. Clarity moved from
0.1's teal to blue so it can't be confused with the brand green. Each advice colour has a `*Wash`
background on which it still reads at ≥ 4.5:1 (used for the fix chip).

## Type

- Interface: Atkinson Hyperlegible Next (Braille Institute; built for legibility), fallback Segoe UI.
- Writer's text and fixes: Literata (built for long reading on screens).
- Scale (px): 12, 13, 15, 17, 20, 26. Android uses platform fonts to keep the APK small.

## Space, shape, motion

4 px grid (`space-1` … `space-10`). Radii 4, 6, 10, 14, pill. Motion: 120 ms for hover and press,
180 ms for cards rising, one easing curve (`cubic-bezier(0.2, 0, 0, 1)`), and everything respects
`prefers-reduced-motion`. No gradients on interface surfaces (the only gradient is inside the
logo), no glass effects.

## Shared components

- **Marks in the text.** 2 px underline in the advice colour (3 px when its card is open). Pattern
  per category so colour isn't the only cue.
- **Suggestion card.** Category label chip, short title, close button; then *was → fix* with the
  fix as a large Literata chip on the category wash; one-line reason; quiet text actions
  (Ignore, Add to my words, Pause on this site); footer "Checked on this device". Same anatomy in
  the extension overlay, Studio's margin notes and the Android editor.
- **Status chip.** Count of suggestions in brand green; a brand tick on white when clear; a
  spinner ring while checking. Bottom-right of multi-line fields, inside the right edge of
  single-line ones.
- **Ghost prediction.** The rest of the word in `ink3`, then a small `Tab` key chip.
- **Settings rows.** Label and one-line hint on the left, control on the right, grouped in
  bordered blocks (extension popup, Studio Settings, Android Settings).
- **Keyboard strip.** Three slots: the literal word in quotes, the best word (bold) or the
  engine's correction (brand text on brand wash), an alternative. The Writiq symbol at the left
  opens the toolbar (Fix all, Emoji, Paste, Settings).

## Screens

Captured from the real builds by the browser test rig (`tools/browser-rig/shots.mjs`,
`tools/browser-rig/studio-shots.mjs`): [`screens/`](screens/).

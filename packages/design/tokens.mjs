// Writiq design tokens: the single source for every surface.
// `node scripts/build-tokens.mjs` writes generated/tokens.css (web, desktop, extension) and the Android
// Tokens.kt. Edit values here, never in the generated files.
//
// Brand (fixed by the approved brand sheet): Primary Green #0F6B4B, Accent Green #22C06B,
// Dark Graphite #1F2933. Everything else is derived to sit quietly around them: neutrals are
// graphite with a faint green cast, so greys never look blue next to the logo.
//
// Contrast (WCAG 2.2, checked by scripts/build-tokens.mjs): body and secondary text >= 4.5:1 on
// every surface; ink-3 (hints) >= 4.5:1 on surface; advice colours >= 4.5:1 so they can carry text;
// focus rings >= 3:1 against the surface.

export const brand = {
  green: '#0F6B4B',
  accent: '#22C06B',
  graphite: '#1F2933',
};

export const themes = {
  light: {
    bg: '#F3F5F4',          // app canvas behind sheets and panels
    surface: '#FFFFFF',     // sheets, cards, popups
    surface2: '#EEF2F0',    // hover, inset wells, segmented track
    raised: '#FFFFFF',      // floating cards (with shadow)
    line: '#DBE2DE',
    lineStrong: '#C3CDC8',
    ink: '#1F2933',
    ink2: '#46525C',
    ink3: '#65717B',
    brand: '#0F6B4B',
    brandHover: '#0B5A3F',
    onBrand: '#FFFFFF',
    brandWash: '#E5F3EB',
    brandText: '#0F6B4B',   // brand-coloured text and links
    accent: '#22C06B',      // marks only (dots, ticks, leaf); never text on white
    focus: '#0F6B4B',
    correctness: '#C2372C',
    clarity: '#235FC4',
    style: '#7A40C2',
    audience: '#985C00',
    correctnessWash: '#FBEAE8',
    clarityWash: '#E7EFFC',
    styleWash: '#F2EAFB',
    audienceWash: '#FBF0DF',
    danger: '#C2372C',
    shadowPop: '0 12px 32px -12px rgba(31, 41, 51, 0.28), 0 0 0 1px rgba(31, 41, 51, 0.08)',
    shadowSheet: '0 1px 2px rgba(31, 41, 51, 0.06), 0 8px 24px -16px rgba(31, 41, 51, 0.22)',
  },
  dark: {
    // Designed, not inverted: surfaces step up in lightness as they come forward, and the brand
    // switches to the accent green, which reads on dark where the primary green would sink.
    bg: '#0E1215',
    surface: '#151A1E',
    surface2: '#1C2227',
    raised: '#1F262C',
    line: '#29323A',
    lineStrong: '#3A454E',
    ink: '#E6EBE9',
    ink2: '#AEB8B4',
    ink3: '#8D9894',
    brand: '#22C06B',
    brandHover: '#3CD283',
    onBrand: '#06190F',
    brandWash: '#13301F',
    brandText: '#4ED68C',
    accent: '#22C06B',
    focus: '#4ED68C',
    correctness: '#FF7D6E',
    clarity: '#80AAFF',
    style: '#C49DFF',
    audience: '#F0B24E',
    correctnessWash: '#3A2023',
    clarityWash: '#1B2943',
    styleWash: '#2D2343',
    audienceWash: '#382B17',
    danger: '#FF7D6E',
    shadowPop: '0 16px 40px -12px rgba(0, 0, 0, 0.6), 0 0 0 1px rgba(255, 255, 255, 0.06)',
    shadowSheet: '0 1px 2px rgba(0, 0, 0, 0.4), 0 12px 32px -18px rgba(0, 0, 0, 0.7)',
  },
};

// 4 px grid.
export const space = { 1: 4, 2: 8, 3: 12, 4: 16, 5: 20, 6: 24, 8: 32, 10: 40 };
export const radius = { xs: 4, sm: 6, md: 10, lg: 14, pill: 999 };
// Interface type scale (px). The writer's own text has its own size setting.
export const type = { xs: 12, sm: 13, md: 15, lg: 17, xl: 20, xxl: 26 };
export const motion = { fast: '120ms', base: '180ms', ease: 'cubic-bezier(0.2, 0, 0, 1)' };
export const fonts = {
  ui: "'Atkinson Hyperlegible Next Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif",
  text: "'Literata Variable', 'Iowan Old Style', Georgia, serif",
  mono: "ui-monospace, 'Cascadia Code', Consolas, monospace",
};

// Text/background pairs that must meet a minimum contrast in both themes.
export const contrastChecks = [
  ['ink', 'surface', 4.5], ['ink2', 'surface', 4.5], ['ink3', 'surface', 4.5], ['ink2', 'bg', 4.5],
  ['brandText', 'surface', 4.5], ['onBrand', 'brand', 4.5], ['focus', 'surface', 3],
  ['correctness', 'surface', 4.5], ['clarity', 'surface', 4.5], ['style', 'surface', 4.5], ['audience', 'surface', 4.5],
  ['correctness', 'correctnessWash', 4.5], ['clarity', 'clarityWash', 4.5], ['style', 'styleWash', 4.5], ['audience', 'audienceWash', 4.5],
  ['ink', 'raised', 4.5], ['ink2', 'surface2', 4.5],
];

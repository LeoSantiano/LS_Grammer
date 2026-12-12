# Design research record

Reference screens studied on Mobbin (December 2026) before the 0.2 redesign, what each does well,
where it falls short, and what Writiq takes from it. Links open the screen on Mobbin.

## Inline correction and AI results in an editor

| Reference | Works | Falls short | Writiq takes |
| --- | --- | --- | --- |
| [Grammarly editor](https://mobbin.com/screens/ab2250b7-10eb-4254-9f88-01d34329e762) | One score bar, category filters (All / Grammar / Clarity / Delivery), short card titles ("Correct article usage") | A second rail of 12 feature icons and an upsell card compete with the writing; the panel takes a third of the page | Category filters with counts; short, plain titles. Not: the icon rail or upsells. |
| [Confluence AI result](https://mobbin.com/screens/dd2bcb8c-3a64-4168-a614-b821d293df08) | The result is anchored under the text it changes, with *Discard · Refine · Insert below · Replace*, and a "verify results" line | Feedback thumbs and branding fill the footer | The anchored result card and its four actions, in that order, for rewrites. Writiq's fact lock replaces the generic "verify" line with specific warnings. |
| [Hashnode rewrite menu](https://mobbin.com/screens/092a8062-a1d1-47e9-beee-49031a9832d5) | A focused input on top and a plain list of verbs below ("Improve writing", "Simplify language") | No previews and no shortcuts | The quick panel and rewrite menu: type an instruction or pick a verb, each with a key. |
| [Wix Content AI](https://mobbin.com/screens/8bfea558-6c3d-4c1f-92a0-cdc9856b01bf) | Actions grouped by intent (*Rephrase / Fix / Shorten / Expand*, then *Create content*) | Purple "AI sparkle" styling on everything | Grouping by intent. Not: the sparkle iconography. Writiq marks AI output with the brand leaf only where AI was actually used. |
| [GoFundMe suggestions](https://mobbin.com/screens/b978e41a-7919-43b2-8cb5-fd30bbb3b426) | A two-way switch between *Enhanced* and *Spell check only*, and a legend of what kinds of change were made | Changes aren't marked in the text, so they can't be reviewed one by one | A legend of change kinds above a rewrite. Each change stays individually reviewable, as Writiq already does. |

## Fast, keyboard-first surfaces

| Reference | Works | Writiq takes |
| --- | --- | --- |
| [Supabase command menu](https://mobbin.com/screens/9b4725f5-e038-4fc7-98ad-64a59f74b4d7) | Small caps group headings, right-aligned key hints, one input | The quick panel layout: search/instruction field, grouped actions, key hints on the right. |
| [Graphite command menu](https://mobbin.com/screens/c51b44f5-056e-40b3-91b0-bfa98c755693) | Two-key sequences shown as `G then I`; compact 32 px rows | Row height and key-hint style (`kbd` chips) across desktop and extension. |
| [Obvious shortcuts sheet](https://mobbin.com/screens/d1f418bb-9d1a-40b6-a7b5-7b294ef64703) | Every shortcut in one searchable sheet, grouped | A shortcuts sheet on `?` in the desktop app. |

## Settings and the extension popup

| Reference | Works | Writiq takes |
| --- | --- | --- |
| [Linear preferences](https://mobbin.com/screens/d4e47b31-9152-40c7-a400-c6725e8de647) | Rows in bordered groups: label and one-line description on the left, the control on the right; separate Light and Dark theme choices under "System preference" | The row pattern for Settings (desktop, Android) and the extension popup; System / Light / Dark theme choice. |
| [Loom extension popup](https://mobbin.com/screens/f43ae609-ba0f-472e-8263-2d977a937eef) | Each device is a full-width row with its state ("On") on the right; one primary action | A popup made of state rows with the site switch first, and the local-processing status as a visible row, not small print. |

## Mobile and keyboard

| Reference | Works | Writiq takes |
| --- | --- | --- |
| [iOS suggestion strip (Google TV)](https://mobbin.com/screens/0b1fd184-4fe3-4f5b-8b2e-636e0c14dc16), [Beside](https://mobbin.com/screens/efec250d-18dc-41d3-9a88-a23506269ca9) | Three slots: the literal word in quotes on the left, the best guess in the middle, alternatives right; thin dividers | The Writiq keyboard strip: literal, **best** (centre, bold), alternative. When Writiq has a correction, the centre slot is tinted green and the space bar applies it. |
| [GitHub token row](https://mobbin.com/screens/f244d976-1a65-4733-8fa1-c2453d4fed88) | Context chips sit above the keys instead of covering the field | The keyboard toolbar row (Check · Rewrite · Tone · Translate) that swaps with the strip. |
| [Universe AI menu](https://mobbin.com/screens/aaa5c261-713f-4eaa-91b4-9d577d7df630) | Rewrite verbs in a menu over the keyboard, each with an icon | Rewrite actions from the keyboard toolbar open as a compact list over the keys. |
| [Deepstash action chips](https://mobbin.com/screens/d2c545ec-df6f-40ce-acf7-72b714502b78) | A scrollable row of actions (*Spell Check · Rephrase*) at the top of the editor, one primary button at the bottom | The Android editor's action row and single bottom action. |
| [GoFundMe sheet](https://mobbin.com/screens/ee4b5ef1-a4b8-4497-a9d2-5985d893abe1) | Bottom sheet with a two-way switch and two clear buttons | Android suggestion and rewrite sheets. |
| [Craft assistant](https://mobbin.com/screens/d18181b0-d798-498a-b230-29e80b628153) | Suggested actions plus "Your prompts", with a custom-prompt entry | Saved prompts in the quick panel and Android rewrite sheet (later). |

## Direction that came out of it

**Intelligent minimalism, with the writing in front.** Interface chrome is graphite and
white (or graphite-dark), quiet enough that the only strong colours on screen are the brand green
(things Writiq is offering) and the four advice colours (things in your text). Every surface uses
the same three-part language:

1. **Marks in the text**: an underline in the advice colour, never a highlight that hides the words.
2. **A card next to the text**: title, the fix as a large tappable chip, a one-line reason, then
   quiet text actions. Same shape in the extension, desktop, Android and the keyboard.
3. **A compact command surface** for everything else: the quick panel on Windows, the popup in the
   browser, the toolbar row on the keyboard.

What Writiq deliberately does **not** take: feature rails, AI sparkles everywhere, upsell cards,
gradients on interface surfaces (the only gradient is inside the approved logo), glass effects.

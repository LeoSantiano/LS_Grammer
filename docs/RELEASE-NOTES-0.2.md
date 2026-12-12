## Writiq 0.2: fixes for the extension and Windows shortcut, the approved brand everywhere, and the Writiq keyboard

### Fixes for what was reported
- **Extension wouldn't load through *Load unpacked*:** the package nests the extension one folder deep. The install steps now say which folder to pick.
- **Extension did nothing in many places:** it now works in tabs that were open before install, in single-line inputs, in iframes and shadow DOM, and on a cold start. Word predictions are new (Tab accepts, Esc dismisses). Password, email, payment and spell-check-off fields are still never read.
- **Ctrl+Alt+W failed in Notepad:** the app in front saw a lone Alt press and opened its menu bar, which swallowed the copy and paste. Writiq now cancels that menu activation, and it starts with Windows.
- Details: `docs/ROOT-CAUSES.md`.

### Redesign
- Approved logo files used byte-for-byte, with the three brand colours; light and dark themes. Shared design tokens are generated for web, extension and Android, and text colours are checked for WCAG contrast on every build (`docs/design/DESIGN.md`, research in `docs/design/RESEARCH.md`).
- Studio, the Windows app, the extension (card, badge, popup) and the Android app all use the new brand.

### Writiq keyboard (Android, new)
- Word predictions, corrections from the on-device engine, autocorrect on space (Delete right after undoes it), a fix for the sentence just written, Fix all, emoji, paste.
- Password, email, web-address and PIN fields get plain keys only; incognito fields are never learned from; no network access.

### Verification
CI run 48961083132 on the final commit: all jobs green.
- Windows runner: 8 of 8 checks, fixing text in Notepad with the shortcut.
- Android 14 emulator: 20 of 20 checks, including typing with the keyboard.
- Web and extension end-to-end tests, engine tests.
- Locally: the extension in Chrome 158 and Edge 159.

Not yet tested: a physical Android phone, and Firefox.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

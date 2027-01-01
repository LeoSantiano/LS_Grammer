# Writiq | Opus 5.5 ke liye development handoff

**1 January 2027 · Santosh Kumar Sethi · Local working copy**

> **Update, 1 January 2027:** ye handoff likhte waqt Android 0.2.4 already published tha. Dono lines ab
> merge ho chuki hain, aur section 4 ka signing conflict Gradle aur CI mein fix ho gaya hai. Current
> state ke liye [STATUS.md](STATUS.md) dekho.

**GitHub se continue karte waqt** `chore/local-release-signing` branch checkout karo. Is handoff ke saath 27 modified aur 13 naye files commit mein include kiye gaye hain. Neeche ka HEAD aur untracked list commit se pehle ka snapshot hai. Clean checkout expected hai. Local signing credentials is commit ka hissa nahi hain.

Opus, Writiq ko current working state se continue karo. Pehla practical sawaal hai ki Samsung Keyboard use karte hue kisi doosre app mein likhne par Writiq sahi waqt pe suggestion dikhata hai ya nahi, aur Apply karne par sirf intended text badalta hai ya nahi. In-app sample pass hua hai. Cross-app experience ka proof abhi pending hai.

## 1. Sabse pehle sahi checkout identify karo

| Item | Handoff ke waqt ki state |
| --- | --- |
| Local Git root | `D:\Xolver\Writiq\LS_Grammer` |
| Origin | https://github.com/LeoSantiano/LS_Grammer |
| Branch | `chore/local-release-signing` |
| Local HEAD | `2068a74` — Android aur Microsoft Store ke liye local signing integration |
| Local changes | Is document se pehle 27 modified aur 13 untracked files. Remote ko fresh fetch karke compare nahi kiya gaya. |
| Android | 0.2.2, versionCode 4. Stable ID `app.writiq`, Preview ID `app.writiq.preview` |
| Root, Studio, Windows, extension | 0.2.1. Release publish hone ka current proof verify nahi hua. |

Parent folder Git root nahi hai. Agar sirf GitHub clone mila hai, pehle verify karo ki neeche diye gaye local files bhi available hain. HEAD match hona kaafi nahi hai. Missing files ko scratch se recreate karne se pehle original working copy se reconcile karo. Existing changes reset, clean ya overwrite mat karo.

```powershell
Set-Location 'D:\Xolver\Writiq\LS_Grammer'
git status --short --branch --untracked-files=all
git log -5 --oneline
git diff --stat
git diff --cached --stat
Get-Content AGENTS.md, CLAUDE.md
```

Untracked files ka content plain `git diff` mein nahi dikhega. Khaas taur par `AGENTS.md`, Android ke `live/`, `ui/AndroidUpdates.kt`, `ui/LiveSuggestionsSetup.kt`, `ui/ModelDownloadService.kt`, `ui/UpdateNotice.kt`, `res/xml/live_suggestions.xml`, Preview resources, naye Android tests, `apps/studio/src/lib/updates.ts` aur `apps/studio/test/updates.test.mjs` check karo.

## 2. Product ka intent aur tumhari autonomy

Writiq ne LS Grammar ko replace kiya hai. Consumer name **Writiq** hai. GitHub repo ki spelling aur history preserve karo. Brand lines “Better writing. Without limits.” aur “Write smarter. Stay free.” hain.

Santosh ka goal ek free, private writing assistant hai jo everyday writing, correction, paraphrasing, tone, clarity, translation aur drafting mein genuinely useful ho. Grammarly, QuillBot, DeepL Write, Wordtune, ProWritingAid aur LanguageTool quality benchmarks hain. Inke saath feature parity abhi establish nahi hui hai.

`CLAUDE.md` mein full mandate hai. Architecture, UX, model selection, testing aur priorities par apna judgment use karo. Neeche ka sequence current evidence par based recommendation hai. Better evidence mile toh direction change karo aur reason record karo.

- Checking aur rewriting device par chalein. Account, subscription, paid API key ya hosted inference ki dependency mat introduce karo. Writing, clipboard aur private fields ko logs ya network mein mat bhejo.
- Model download user initiate karta hai. Windows aur Android mein GitHub update checks ka opt-out hai. In network requests aur local writing processing ka difference `PRIVACY.md` mein maintain karo.
- Indian English, names aur Hinglish ko respect karo. “Prepone” aur “do the needful” ko Indian English mein errors mat banao. Worldwide audience mode mein optional advice useful ho sakti hai.
- Rewrites mein names, dates, numbers, quotes, URLs, email aur negation preserve karo. Difference visible rahe aur final choice writer ki ho. Fact warnings ki accuracy ko real outputs par measure karo.

## 3. Existing product ka map

| Area | Code kahan hai | Abhi kya milta hai |
| --- | --- | --- |
| Shared checking | `crates/writiq-engine`, `crates/writiq-cli` | English spelling, grammar, punctuation, clarity, style aur audience advice. Indian, British, US, Canadian aur Australian variants. |
| Bridges | `crates/writiq-wasm`, `packages/engine-wasm`, `crates/writiq-android` | Browser ke liye WASM aur Android ke liye JNI. Emoji ke baad offsets aur replacement boundaries test karo. |
| Studio | `apps/studio`, `packages/design` | Svelte 5, CodeMirror, shared design, drafts, suggestions, Fix all, undo, settings aur rewrite review. Browser-only Studio mein native AI available nahi hai. |
| Windows | `apps/desktop/src-tauri`, Studio frontend | Tray aur Ctrl+Alt+W se selected text check, review, paste-back aur clipboard restore. External apps mein inline underlines abhi nahi hain. |
| Chrome/Edge | `apps/extension/src/content`, `background.ts`, `predict.ts`, `popup.ts` | MV3 extension, inline corrections aur current-word completion. Google Docs canvas unsupported hai. Firefox package pending hai. |
| Android | `apps/android/app/src/main/java/app/writiq/` | Kotlin app, selection action, share, spell checker, optional keyboard, Live Suggestions aur local AI integration. Keyboard current word complete karta hai. Swipe aur next-word prediction pending hain. |
| Local AI | `crates/writiq-ai`, `models/` | llama.cpp aur Qwen3.5 model options. Real-model quality, speed aur memory abhi establish karne hain. English checking aur multilingual AI translation ki coverage alag hai. |

## 4. Release se pehle signing conflict resolve karo

**Local AGENTS.md ka rule har platform aur build type par apply hota hai.** Sirf existing owner-approved signing identity use karo, including Preview, tests aur CI. Missing ya incompatible identity par affected signing aur distribution rok do. Independent source checks continue kar sakte ho. Signing files Git ke bahar rakho. Passwords ya key material chat, logs aur patches mein expose mat karo.

- `apps/android/app/build.gradle.kts` mein release config keystore missing hone par debug signing choose karta hai. Preview release config inherit karta hai. Default debug path bhi inspect karo.
- `.github/workflows/ci.yml` mein temporary test key ka fallback mention hai. `docs/RELEASING.md` mein nayi key banane ki purani guidance hai. In paths ko owner rule ke saath align karo. CI trigger karne se pehle bhi ye check karo.
- Approved identity unavailable hone ka test aisa ho ki signing se pehle clear failure mile. Existing installed app ke update ke liye package ID, signing certificate aur versionCode verify karo. Stable aur Preview alag apps hain.
- Windows Store MSIX aur standalone installer ki release requirements alag verify karo. Signing integration commit hona distribution readiness ka proof nahi hai.

## 5. Android par last confirmed checkpoint

`docs/STATUS.md` ke end mein physical-phone result hai. Upar ka 0.2.0 overview purana hai. Dono ko ek hi build ka result mat samajhna.

- Samsung Galaxy S21 FE, SM-G990B2, Android 16, Samsung Keyboard. Signed Writiq Preview 0.2.2 build 4 USB se install hua tha. Grammarly 2.128.0 installed tha. Grammarly plan aur side-by-side results record nahi hue.
- Indian English sample letter par 7 suggestions aaye, jinmein 5 correctness, 1 clarity aur 1 audience the. **Fix 5** ne paanch corrections apply kiye aur Indian English aur Romanized Hindi preserve ki.
- Is result se external editors, Writiq keyboard on phone, competitor comparison ya real-model inference verify nahi hote. Installed build aur current local edits ka match dobara check karo.

### Live Suggestions ka actual flow

Android source root ke andar `ui/LiveSuggestionsSetup.kt`, `live/LiveSuggestionsService.kt` aur `live/SuggestionPopup.kt` se start karo. Manifest aur accessibility XML bhi dekho.

1. Consent, visible keyboard aur focused editable field required hain. Writiq khud, Android Settings, passwords, sensitive fields aur unsupported input types skip hote hain. In-app sample se service exercise nahi hoti.
2. Current code 3–4000 characters leta hai aur 350 ms wait karta hai. Ye configured delay hai. Actual end-to-end latency measure karo.
3. Check ke pehle aur baad node aur text dobara validate hote hain. Popup se review, dismiss ya apply kar sakte hain.
4. Apply mein range replace karke poora updated text Android ke ACTION_SET_TEXT ko diya jata hai. Phir caret restore karne ki koshish hoti hai. Rich formatting, composing text, selected range, repeated phrases aur emoji ke saath data loss ka risk specifically test karo. Action success ke baad actual field read-back verify karo.

### Same-phone benchmark ka recommended protocol

Same device, keyboard, app version, locale aur synthetic inputs rakho. Dono assistants ko alag runs mein test karo taaki overlays interfere na karein. Grammarly plan aur connectivity record karo. Real messages send karne ki zaroorat nahi hai.

| Test | Kya observe karna hai |
| --- | --- |
| Email draft, messaging draft, browser textarea, rich editor | Setup steps, first visible suggestion, apply, dismiss, keyboard overlap, unsupported fields |
| Rapid edits, app switch, field switch, keyboard hide, rotation | Purana popup disappear ho. Delayed result galat field ko edit na kare. |
| Password, numeric, email-address field, suggestions disabled, blocked app | Synthetic input use karo. Private text read, show ya retain na ho. Per-app blocking ki availability verify karo. |
| Cold start, warm typing, airplane mode | Har case ka sample count, median aur p95 input-to-visible latency, misses aur failed replacements alag report karo. |
| Writiq keyboard aur Samsung Keyboard | Autocorrect, undo, word completion, key size, TalkBack aur typing comfort separately compare karo. |

Synthetic examples se start karo. Ye proposed cases hain, recorded results nahi hain.

- “She go to the office every day.” — agreement correction aur caret check karo.
- “Kal milte hain, Santosh. Please prepone the meeting.” — Indian English aur worldwide mode compare karo.
- “I did not approve INR 1,25,000 for Aditya on 12 March.” — shorten aur formal rewrite mein negation, amount, name aur date verify karo.
- “🙂 I recieved the file. I recieved the file.” — second occurrence apply karke first occurrence aur emoji intact verify karo.

Har failure ke saath app, version, input, expected, observed, reproduction rate aur minimal regression test rakho. Device unavailable ho toh comparator result pending mark karo aur independent fixes continue karo.

## 6. Baaki important work

**Updates.** Android mein `AndroidUpdates.kt`, `UpdateNotice.kt` aur Studio mein `updates.ts`, settings aur app startup inspect karo. Latest stable GitHub release, uploaded matching asset, opt-out, offline, retry aur missing release test karo. Android asset pattern `writiq-android-<version>.apk` hai. Mixed versions ke saath workflow tag aur actual filenames compare karo. Preview ko stable APK in-place update ke roop mein offer na ho.

**Real local AI.** Android mein `ModelDownloadService.kt`, `Rewrite.kt` aur engine bridge inspect karo. Supported device par model download, cancel, interrupted download, integrity failure, low storage, offline restart aur actual rewrite run karo. Model, hardware, peak memory, first output time, total latency aur factual drift record karo. Model missing ya unsupported ho toh core checking usable rehni chahiye.

**Browser regression.** Santosh ne unpacked extension ki visibility, predictions aur corrections ka issue report kiya tha. Earlier Chrome 158 aur Edge 159 Windows checks successful record hue the. Current package ko fresh profile aur pehle se open tabs dono mein verify karo. Direct manifest folder load karo. Textarea, input, contenteditable, iframe, shadow DOM, protected fields aur Edge ke built-in Tab prediction conflict cover karo. `docs/ROOT-CAUSES.md` dekho.

**Windows aur Studio.** Notepad shortcut, Replace, Cancel, clipboard restoration aur source app focus verify karo. Studio mein single fix, Fix all, undo, draft recovery, audience toggle, phone layout aur fact warning regression cover karo.

## 7. Evidence aur repeatable checks

Is handoff ke waqt Node 24.15.0 par ye teen checks fresh run hue. Repo root se installed dependencies ke saath repeat kar sakte ho.

```powershell
node --test apps/studio/test/updates.test.mjs
Push-Location apps/studio
.\node_modules\.bin\svelte-check.cmd --tsconfig ./tsconfig.json
Pop-Location
Push-Location apps/extension
.\node_modules\.bin\tsc.cmd --noEmit -p tsconfig.json
Pop-Location
```

- Windows update logic ke 3/3 Node tests pass hue. Studio mein 0 errors aur 0 warnings. Extension TypeScript exit code 0.
- Is shell ke PATH mein pnpm, cargo aur java available nahi the. Full Rust, Gradle, Playwright, native builds, device tests, signing aur release workflow is pass mein rerun nahi hue.
- Historical engine baseline mein 31/31 known mistakes correctly fix hue aur 24 clean sentences par zero flags the. Published text audit mein 28,223 words par 6.9 suggestions per 1,000 words the. Ye suggestion density hai. Har suggestion ko false positive count mat karo.

Toolchain available hone par `README.md`, `docs/QUALITY.md` aur CI se prerequisites verify karo. Repo pnpm 10.12.1 specify karta hai. Relevant checks mein `cargo test -p writiq-engine`, `pnpm wasm`, `pnpm studio:build`, `pnpm test:e2e`, `pnpm extension:build` aur `pnpm --filter @writiq/extension test:e2e` shamil hain. Android mein SuggestTest, LiveSuggestionsTest aur AndroidUpdatesTest run karo. Platform smoke scripts `scripts/android-smoke.sh` aur `scripts/windows-smoke.ps1` ko signing aur device prerequisites check karne ke baad use karo.

## 8. Agla progress report

Pehle existing local changes preserve karo aur signing conflict address karo. Phir highest-impact reproducible writing issue ko fix karke same scenario rerun karo. Architecture badalne ki zaroorat ho toh evidence ke basis par decide karo.

Santosh ko concise Hinglish update do. Kaunsa build kis device par run hua, user ko kya improvement dikhega, kaunse tests pass ya fail hue, kya abhi unverified hai aur next priority kya hai, ye clearly batao. `docs/STATUS.md` mein historical aur current evidence separate rakho. Public release, competitor parity ya device success tabhi claim karo jab uska direct proof ho.

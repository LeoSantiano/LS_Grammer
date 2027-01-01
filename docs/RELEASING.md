# Releasing

CI builds the Windows installers, Android APK and web apps on every push
(`.github/workflows/ci.yml`). Public store releases also require publisher
accounts and the release setup below.

## Getting the setup files

Every CI run keeps the Windows installer, the Android APK and the extension zip as run artifacts
for 30 days. For a longer-lived download page, start the CI workflow by hand ("Run workflow" on
the Actions tab) with **draft release** ticked. Once every build and device test has passed, it
replaces any earlier draft for the same version with a new draft release `v<version>` holding
those files. The draft requires the Android release signing key. Publish it from the Releases
page when it is ready for users.

Windows and Android check GitHub's latest public stable release. For each bug-fix release,
increment the patch version, prepare a draft, then publish it as the latest stable release under
`v<version>`. Include `Writiq_<version>_x64-setup.exe` and `writiq-android-<version>.apk` so both apps
can offer the update. Use the same Android release signing key as the previous public APK so
installed copies can update in place.

## Version numbers

Change the version in all of these together:

- `package.json` and `apps/*/package.json`
- `apps/desktop/src-tauri/tauri.conf.json`
- `apps/extension/public/manifest.json`
- `apps/android/app/build.gradle.kts` (`versionName`, and increase `versionCode`)

The Rust workspace version identifies the engine and libraries. Update it when releasing those components.

## Shared local signing

Place the shared `.signing` directory beside the repository checkout. For a
checkout elsewhere, set `WRITIQ_SIGNING_DIR` to the absolute path of that directory.
Keep the directory outside Git and load `passwords.env` only in the signing process.
Git also ignores any .signing directory and private key files inside the checkout.

## Windows

For the Microsoft Store, fill in `identityName`, `publisher` and `publisherDisplayName`
in `.signing/windows-store.properties` using the app's **Product identity** page
in Partner Center. With the Windows SDK, Rust and the app's pnpm dependencies
installed, run these commands from the repository root:

```powershell
pnpm wasm
pwsh -File scripts/build-windows-store.ps1
```

The script builds an x64 MSIX in `target/msix/`. Submit the Store package unsigned
so Microsoft can sign it during publishing.
[Microsoft Store signing guidance](https://learn.microsoft.com/windows/msix/package/sign-msix-package-guide)

For local sideloading, run the same script with `-LocalTest`. This uses
`windows-test.pfx` and its password from the shared directory. Trust the public
`windows-test.cer` on the test machine before installing. Use `-ExecutablePath` to
package an existing x64 Writiq desktop executable from the same version.

### Direct-download Windows installers

The installer works unsigned, but Windows SmartScreen warns before running it. To sign:

1. Obtain a code-signing certificate (an OV or EV certificate from a certificate authority, or
   Microsoft's Trusted Signing service). This has a yearly cost.
2. Configure Tauri's signing (`bundle.windows.certificateThumbprint`, or `signCommand` for a
   cloud signing service) and provide the certificate to the Windows CI job as a secret.

## Android

For a local APK, run `.\gradlew.bat :app:assembleRelease` from `apps/android` on
Windows (or `./gradlew :app:assembleRelease` on Linux). Prepare the Rust JNI
libraries as in the Android CI job. Gradle reads `android-release.p12` and
`WRITIQ_ANDROID_STORE_PASSWORD` from the shared signing directory. The keystore
alias is `writiq-android`. Before distributing an update, run
`apksigner verify --print-certs` on both the new APK and the APK it replaces.
Compare their signer certificate SHA-256 digests and check that the new APK has
the same application ID and a higher `versionCode`. Then test installing the new
APK over the old one on a device or emulator with the old app's data in place.

Every build type uses that key (see [AGENTS.md](../AGENTS.md)). Gradle's `verifySigningIdentity`
task runs before any APK or bundle is packaged and stops the build if the key is missing or its
certificate is not the one on the published APKs (SHA-256 `04bf30e7…0c1524`). Compiling and unit
tests work without the key.

In CI, the Android job compiles, tests and builds the native library without the key, but makes no
APK and skips the emulator test until the key is in the repository secrets. Each run keeps the
native library as the `android-native-libraries` artifact. To package locally without the Android
NDK, unpack it into `apps/android/app/src/main/jniLibs`; an older copy there means an older engine.

Use `:app:assemblePreview` when you need to try a build alongside an existing installation.
The separate Writiq Preview app has its own storage and stays off the public APK update channel.

To let CI sign releases:

1. Use the existing `android-release.p12`. Never create another key: installed copies accept updates
   only from this one.
2. Add four repository secrets in GitHub (*Settings*, *Secrets and variables*, *Actions*):
   `WRITIQ_ANDROID_KEYSTORE_BASE64` (the output of `base64 -w0 android-release.p12`),
   `WRITIQ_ANDROID_KEYSTORE_PASSWORD`, `WRITIQ_ANDROID_KEY_ALIAS` (`writiq-android`), `WRITIQ_ANDROID_KEY_PASSWORD`
   (the same as the store password).
3. CI then signs the APK with that key. Each run also keeps a signed Writiq Preview, the build with
   Live Suggestions, as the `android-preview` artifact. It installs beside the public app.

For Google Play: register a developer account (one-time fee) and build the bundle with
`./gradlew :app:bundlePlay`. Set up Play App Signing with the existing app signing key, so copies
installed from GitHub can update in place. The Play build leaves updates to Google Play and includes
Live Suggestions, so complete the Accessibility declaration as well as the Data safety form, and
describe the focused-field access in the store listing. See [the privacy policy](../PRIVACY.md).

## Browser extension

Upload `writiq-extension-<version>.zip` from the CI artifacts to the Chrome Web Store (one-time
developer fee) and to Microsoft Edge Add-ons (free). Both ask for a privacy policy:
[PRIVACY.md](../PRIVACY.md) covers it.

## Writiq Studio on the web

`apps/studio/dist` is a static site. Any static host works, including GitHub Pages. Serve it over
HTTPS.

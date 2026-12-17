# Releasing

CI builds the Windows installers, Android APK and web apps on every push
(`.github/workflows/ci.yml`). Public store releases also require publisher
accounts and the release setup below.

## Getting the setup files

Every CI run keeps the Windows installer, the Android APK and the extension zip as run artifacts
for 30 days. For a longer-lived download page, start the CI workflow by hand ("Run workflow" on
the Actions tab) with **draft release** ticked. Once every build and device test has passed, it
replaces any earlier draft for the same version with a new draft release `v<version>` holding
those files. A draft is visible only to people with write access to the repository; publishing it
(which also creates the tag) is a separate, deliberate step in the Releases page.

## Version numbers

Change the version in all of these together:

- `Cargo.toml` (`[workspace.package] version`)
- `package.json` and `apps/*/package.json`
- `apps/desktop/src-tauri/tauri.conf.json`
- `apps/extension/public/manifest.json`
- `apps/android/app/build.gradle.kts` (`versionName`, and increase `versionCode`)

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
alias is `writiq-android`. Verify the APK with `apksigner verify --print-certs` before
distribution. Use the original signing key when updating an already released APK.

Without a release key, CI signs the APK with a temporary test key: it installs for testing, but
each build has a different key, so updates between test builds need an uninstall first.

To sign releases:

1. Create a key once and keep it safe; losing it means you can never update the app:
   `keytool -genkeypair -v -keystore writiq.jks -alias writiq -keyalg RSA -keysize 4096 -validity 10000`
2. Add four repository secrets in GitHub (*Settings*, *Secrets and variables*, *Actions*):
   `WRITIQ_ANDROID_KEYSTORE_BASE64` (the output of `base64 -w0 writiq.jks`),
   `WRITIQ_ANDROID_KEYSTORE_PASSWORD`, `WRITIQ_ANDROID_KEY_ALIAS`, `WRITIQ_ANDROID_KEY_PASSWORD`.
3. CI then signs the APK with that key.

For Google Play: register a developer account (one-time fee), build an app bundle with
`./gradlew bundleRelease`, and complete the Data safety form. Writiq collects no data; the only
network use is downloading AI models the user asks for.

## Browser extension

Upload `writiq-extension-<version>.zip` from the CI artifacts to the Chrome Web Store (one-time
developer fee) and to Microsoft Edge Add-ons (free). Both ask for a privacy policy:
[PRIVACY.md](../PRIVACY.md) covers it.

## Writiq Studio on the web

`apps/studio/dist` is a static site. Any static host works, including GitHub Pages. Serve it over
HTTPS.

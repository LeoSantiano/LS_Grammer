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

Without a release key, CI signs the APK with a temporary test key: it installs for testing, but
each build has a different key, so updates between test builds need an uninstall first.

Use `:app:assemblePreview` when you need to try a build alongside an existing installation.
The separate Writiq Preview app has its own storage and stays off the public APK update channel.

To sign releases:

1. Create a key once and keep it safe; losing it means you can never update the app:
   `keytool -genkeypair -v -keystore writiq.jks -alias writiq -keyalg RSA -keysize 4096 -validity 10000`
2. Add four repository secrets in GitHub (*Settings*, *Secrets and variables*, *Actions*):
   `WRITIQ_ANDROID_KEYSTORE_BASE64` (the output of `base64 -w0 writiq.jks`),
   `WRITIQ_ANDROID_KEYSTORE_PASSWORD`, `WRITIQ_ANDROID_KEY_ALIAS`, `WRITIQ_ANDROID_KEY_PASSWORD`.
3. CI then signs the APK with that key.

For Google Play: register a developer account (one-time fee), build an app bundle with
`./gradlew bundleRelease`, and complete the Data safety form. See [the privacy policy](../PRIVACY.md)
for the app's update checks and optional model downloads.

## Browser extension

Upload `writiq-extension-<version>.zip` from the CI artifacts to the Chrome Web Store (one-time
developer fee) and to Microsoft Edge Add-ons (free). Both ask for a privacy policy:
[PRIVACY.md](../PRIVACY.md) covers it.

## Writiq Studio on the web

`apps/studio/dist` is a static site. Any static host works, including GitHub Pages. Serve it over
HTTPS.

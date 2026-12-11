# Releasing

CI builds every surface on every push (`.github/workflows/ci.yml`). Turning those builds into
public releases needs a few things only the product owner can provide: signing keys and store
accounts. None of them costs anything to prepare, but some stores charge a registration fee, so
nothing has been published.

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

## Windows

The installer works unsigned, but Windows SmartScreen warns before running it. To sign:

1. Obtain a code-signing certificate (an OV or EV certificate from a certificate authority, or
   Microsoft's Trusted Signing service). This has a yearly cost.
2. Configure Tauri's signing (`bundle.windows.certificateThumbprint`, or `signCommand` for a
   cloud signing service) and provide the certificate to the Windows CI job as a secret.

## Android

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

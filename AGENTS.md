# Writiq repository instructions

## Signing

For every Writiq artifact that requires signing, use only Writiq’s existing, owner-approved signing key for that platform and artifact. This applies to apps, installers, packages, and updates across all platforms, including release, preview, test, and CI builds. Never generate, obtain, or use a different key, including debug, temporary, or fallback keys.

If the approved key is unavailable or its signing identity fails the platform’s update requirements, stop before signing or distributing the affected artifact and report the blocker to the repository owner.

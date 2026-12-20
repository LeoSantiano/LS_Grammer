package app.writiq.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AndroidUpdatesTest {
    @Test
    fun offersANewerVersionUsingNumericVersionOrder() {
        assertEquals("0.10.0", newerAndroidVersion("0.9.8", "v0.10.0", listOf("writiq-android-0.10.0.apk")))
        assertEquals("1.0.0", newerAndroidVersion("0.99.9", "v1.0.0", listOf("writiq-android-1.0.0.apk")))
    }

    @Test
    fun ignoresInstalledOlderAndInvalidVersions() {
        assertNull(newerAndroidVersion("0.3.0", "v0.3.0", listOf("writiq-android-0.3.0.apk")))
        assertNull(newerAndroidVersion("0.10.0", "v0.9.9", listOf("writiq-android-0.9.9.apk")))
        assertNull(newerAndroidVersion("0.3.0", "v0.4.0-rc.1", listOf("writiq-android-0.4.0-rc.1.apk")))
        assertNull(newerAndroidVersion("0.3.0", "v2147483648.0.0", listOf("writiq-android-2147483648.0.0.apk")))
    }

    @Test
    fun requiresTheAndroidArtifactForThatRelease() {
        assertNull(newerAndroidVersion("0.3.0", "v0.4.0", listOf("writiq-android-0.3.0.apk", "Writiq_0.4.0_x64-setup.exe")))
    }

    @Test
    fun requiresAReleaseChecksumAndExpectedSizeBeforeDownloading() {
        val checksum = "a".repeat(64)
        assertEquals(AndroidUpdate("0.4.0", 59_000_000, checksum), verifiedAndroidUpdate("0.4.0", 59_000_000, "sha256:$checksum"))
        assertNull(verifiedAndroidUpdate("0.4.0", 59_000_000, ""))
        assertNull(verifiedAndroidUpdate("0.4.0", 59_000_000, "sha256:invalid"))
        assertNull(verifiedAndroidUpdate("0.4.0", 0, "sha256:$checksum"))
    }
}

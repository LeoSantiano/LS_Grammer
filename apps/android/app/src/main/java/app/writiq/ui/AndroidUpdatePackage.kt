package app.writiq.ui

import android.content.Context
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.os.Build
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlin.coroutines.coroutineContext
import kotlinx.coroutines.ensureActive

internal data class AndroidUpdate(val version: String, val size: Long, val sha256: String)

private val sha256Pattern = Regex("sha256:[0-9a-f]{64}")

internal fun verifiedAndroidUpdate(version: String, size: Long, digest: String): AndroidUpdate? =
    if (size > 0 && digest.matches(sha256Pattern)) AndroidUpdate(version, size, digest.removePrefix("sha256:")) else null

private const val MAX_REDIRECTS = 5
private val downloadHosts = setOf("github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com")

private fun openUpdateDownload(url: URL): HttpURLConnection {
    var target = url
    repeat(MAX_REDIRECTS + 1) {
        if (target.protocol != "https" || target.host !in downloadHosts || target.port !in listOf(-1, 443) || target.userInfo != null) {
            throw IOException("Unexpected update download address")
        }
        val connection = (target.openConnection() as HttpURLConnection).apply {
            connectTimeout = 10_000
            readTimeout = 30_000
            instanceFollowRedirects = false
            setRequestProperty("Accept-Encoding", "identity")
        }
        var keepOpen = false
        try {
            when (val code = connection.responseCode) {
                HttpURLConnection.HTTP_OK -> {
                    keepOpen = true
                    return connection
                }
                301, 302, 303, 307, 308 -> {
                    val location = connection.getHeaderField("Location") ?: throw IOException("Missing update redirect")
                    target = URL(target, location)
                }
                else -> throw IOException("Update download returned HTTP $code")
            }
        } finally {
            if (!keepOpen) connection.disconnect()
        }
    }
    throw IOException("Too many update redirects")
}

@Suppress("DEPRECATION")
private fun verifyPackage(context: Context, apk: File, update: AndroidUpdate) {
    val manager = context.packageManager
    val flags = if (Build.VERSION.SDK_INT >= 28) PackageManager.GET_SIGNING_CERTIFICATES else PackageManager.GET_SIGNATURES
    val installed = manager.getPackageInfo(context.packageName, flags)
    val next = manager.getPackageArchiveInfo(apk.path, flags) ?: throw IOException("Invalid update APK")
    fun version(info: PackageInfo) = if (Build.VERSION.SDK_INT >= 28) info.longVersionCode else info.versionCode.toLong()
    fun signers(info: PackageInfo) = if (Build.VERSION.SDK_INT >= 28) {
        info.signingInfo?.apkContentsSigners.orEmpty().toSet()
    } else {
        info.signatures.orEmpty().toSet()
    }
    val installedSigners = signers(installed)
    if (next.packageName != installed.packageName || next.versionName != update.version || version(next) <= version(installed) ||
        installedSigners.isEmpty() || signers(next) != installedSigners
    ) {
        throw IOException("The APK does not match the installed Writiq app")
    }
}

internal suspend fun downloadAndroidUpdate(context: Context, update: AndroidUpdate, url: URL, onProgress: suspend (Int) -> Unit): File {
    val directory = File(context.cacheDir, "updates")
    if (!directory.mkdirs() && !directory.isDirectory) throw IOException("Cannot create update directory")
    val destination = File(directory, "writiq-${update.version}.apk")
    val partial = File.createTempFile("writiq-", ".part", directory)
    try {
        val digest = MessageDigest.getInstance("SHA-256")
        val connection = openUpdateDownload(url)
        var received = 0L
        var percent = 0
        try {
            connection.inputStream.use { input ->
                partial.outputStream().use { output ->
                    val buffer = ByteArray(64 * 1024)
                    while (true) {
                        coroutineContext.ensureActive()
                        val count = input.read(buffer)
                        if (count == -1) break
                        received += count
                        if (received > update.size) throw IOException("Unexpected update size")
                        digest.update(buffer, 0, count)
                        output.write(buffer, 0, count)
                        val nextPercent = (received.toDouble() * 100 / update.size).toInt()
                        if (nextPercent != percent) {
                            percent = nextPercent
                            onProgress(percent)
                        }
                    }
                }
            }
        } finally {
            connection.disconnect()
        }
        val actual = digest.digest().joinToString("") { "%02x".format(it) }
        if (received != update.size || actual != update.sha256) throw IOException("Update checksum did not match")
        if (!partial.renameTo(destination)) throw IOException("Cannot save the update APK")
        try {
            verifyPackage(context, destination, update)
        } catch (e: Exception) {
            destination.delete()
            throw e
        }
        return destination
    } finally {
        partial.delete()
    }
}

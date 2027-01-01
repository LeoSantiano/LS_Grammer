package app.writiq.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.FileProvider
import app.writiq.R
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONException
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.TimeUnit

private const val REPOSITORY = "LeoSantiano/LS_Grammer"
private val VERSION = Regex("(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)")

private fun versionParts(version: String): List<Int>? {
    val match = VERSION.matchEntire(version) ?: return null
    return match.groupValues.drop(1).map { it.toIntOrNull() ?: return null }
}

internal fun newerAndroidVersion(installed: String, tag: String, apkNames: List<String>): String? {
    if (!tag.startsWith('v')) return null
    val version = tag.drop(1)
    return version.takeIf { "writiq-android-$it.apk" in apkNames && isNewer(installed, it) }
}

private fun isNewer(installed: String, offered: String): Boolean {
    val current = versionParts(installed) ?: return false
    val candidate = versionParts(offered) ?: return false
    val firstDifference = candidate.indices.firstOrNull { candidate[it] != current[it] } ?: return false
    return candidate[firstDifference] > current[firstDifference]
}

private fun downloadUrl(version: String) = URL("https://github.com/$REPOSITORY/releases/download/v$version/writiq-android-$version.apk")

internal class AndroidUpdates(context: Context) {
    private val appContext = context.applicationContext
    private val preferences = context.getSharedPreferences("android_updates", Context.MODE_PRIVATE)
    val installedVersion = context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty()
    val supportsPublicUpdates = context.packageName == "app.writiq" && context.resources.getBoolean(R.bool.updates_from_github)

    enum class Status { Idle, Checking, NoUpdate, Failed }

    var status by mutableStateOf(Status.Idle)
        private set
    var available by mutableStateOf(preferences.getString("available", null)?.takeIf { isNewer(installedVersion, it) })
        private set
    var automatic by mutableStateOf(preferences.getBoolean("automatic", true))
        private set
    var downloadPercent by mutableStateOf<Int?>(null)
        private set
    var downloadMessage by mutableStateOf<String?>(null)
        private set
    var readyVersion by mutableStateOf<String?>(null)
        private set
    private var readyApk: File? = null
    private var dismissed by mutableStateOf(preferences.getString("dismissed", null))
    val notice: String? get() = available?.takeIf { automatic && it != dismissed }

    init {
        if (versionParts(installedVersion) != null) File(appContext.cacheDir, "updates/writiq-$installedVersion.apk").delete()
    }

    fun dismiss(version: String) {
        dismissed = version
        preferences.edit().putString("dismissed", version).apply()
    }

    fun setAutomaticChecks(enabled: Boolean) {
        automatic = enabled
        preferences.edit().putBoolean("automatic", enabled).apply()
    }

    suspend fun check(manual: Boolean = false) {
        if (!supportsPublicUpdates || status == Status.Checking) return
        val now = System.currentTimeMillis()
        val day = TimeUnit.DAYS.toMillis(1)
        val nextCheck = preferences.getLong("next_check", 0)
        if (!manual && (!automatic || nextCheck - now in 1..day)) return
        status = Status.Checking
        try {
            val found = withContext(Dispatchers.IO) { fetchLatest() }?.version
            available = found
            status = if (found == null) Status.NoUpdate else Status.Idle
            preferences.edit().putString("available", found).putLong("next_check", now + day).apply()
        } catch (e: Exception) {
            if (e !is IOException && e !is JSONException) throw e
            status = Status.Failed
            preferences.edit().putLong("next_check", now + TimeUnit.HOURS.toMillis(1)).apply()
        } finally {
            if (status == Status.Checking) status = Status.Idle
        }
    }

    suspend fun download(version: String): Boolean {
        if (!supportsPublicUpdates || available != version || downloadPercent != null) return false
        if (readyVersion == version && readyApk?.isFile == true) return true
        downloadPercent = 0
        downloadMessage = null
        try {
            val release = withContext(Dispatchers.IO) { fetchLatest() }
            if (release?.version != version) {
                available = release?.version
                preferences.edit().putString("available", available).apply()
                downloadMessage = "The available update changed. Check for updates again."
                return false
            }
            val apk = withContext(Dispatchers.IO) {
                downloadAndroidUpdate(appContext, release, downloadUrl(version)) { percent ->
                    withContext(Dispatchers.Main) { downloadPercent = percent }
                }
            }
            readyApk = apk
            readyVersion = version
            return true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            downloadMessage = "Couldn't download or verify the update. Try again."
            return false
        } finally {
            downloadPercent = null
        }
    }

    fun install(context: Context, requestPermission: (Intent) -> Unit) {
        downloadMessage = null
        if (appContext.packageManager.canRequestPackageInstalls()) {
            openInstaller(context)
        } else {
            try {
                requestPermission(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${appContext.packageName}")))
            } catch (e: ActivityNotFoundException) {
                downloadMessage = "Android couldn't open the setting to allow app updates from Writiq."
            } catch (e: SecurityException) {
                downloadMessage = "This device blocks app updates from Writiq."
            }
        }
    }

    fun permissionReturned(context: Context) {
        if (appContext.packageManager.canRequestPackageInstalls()) openInstaller(context)
        else downloadMessage = "Allow app installs from Writiq to finish updating."
    }

    private fun openInstaller(context: Context) {
        val apk = readyApk?.takeIf { it.isFile } ?: return
        val uri = FileProvider.getUriForFile(context, "${appContext.packageName}.updates", apk)
        try {
            context.startActivity(Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            })
        } catch (e: ActivityNotFoundException) {
            downloadMessage = "Android couldn't open the installer."
        } catch (e: SecurityException) {
            downloadMessage = "Android blocked the installer. Check whether this device allows app updates from Writiq."
        }
    }

    private fun fetchLatest(): AndroidUpdate? {
        val connection = (URL("https://api.github.com/repos/$REPOSITORY/releases/latest").openConnection() as HttpURLConnection).apply {
            connectTimeout = 5000
            readTimeout = 5000
            instanceFollowRedirects = false
            setRequestProperty("Accept", "application/vnd.github+json")
            setRequestProperty("User-Agent", "Writiq-Android")
        }
        try {
            when (val code = connection.responseCode) {
                HttpURLConnection.HTTP_NOT_FOUND -> return null
                HttpURLConnection.HTTP_OK -> Unit
                else -> throw IOException("GitHub returned HTTP $code")
            }
            val release = connection.inputStream.bufferedReader().use { JSONObject(it.readText()) }
            if (release.getBoolean("draft") || release.getBoolean("prerelease")) return null
            val assets = release.getJSONArray("assets")
            val uploaded = (0 until assets.length()).mapNotNull { index ->
                val asset = assets.getJSONObject(index)
                asset.takeIf { it.optString("state") == "uploaded" }
            }
            val version = newerAndroidVersion(installedVersion, release.getString("tag_name"), uploaded.map { it.optString("name") }) ?: return null
            val apk = uploaded.first { it.optString("name") == "writiq-android-$version.apk" }
            return verifiedAndroidUpdate(version, apk.optLong("size"), apk.optString("digest"))
        } finally {
            connection.disconnect()
        }
    }
}

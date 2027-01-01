package app.writiq.ui

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONException
import org.json.JSONObject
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

internal fun releasePage(version: String) = "https://github.com/$REPOSITORY/releases/tag/v$version"

internal class AndroidUpdates(context: Context) {
    private val preferences = context.getSharedPreferences("android_updates", Context.MODE_PRIVATE)
    val installedVersion = context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty()
    val supportsPublicUpdates = context.packageName == "app.writiq"

    enum class Status { Idle, Checking, NoUpdate, Failed }

    var status by mutableStateOf(Status.Idle)
        private set
    var available by mutableStateOf(preferences.getString("available", null)?.takeIf { isNewer(installedVersion, it) })
        private set
    var automatic by mutableStateOf(preferences.getBoolean("automatic", true))
        private set
    private var dismissed by mutableStateOf(preferences.getString("dismissed", null))
    val notice: String? get() = available?.takeIf { automatic && it != dismissed }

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
            val found = withContext(Dispatchers.IO) { fetchLatest() }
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

    private fun fetchLatest(): String? {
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
            val apkNames = (0 until assets.length()).mapNotNull { index ->
                val asset = assets.getJSONObject(index)
                asset.getString("name").takeIf { asset.getString("state") == "uploaded" }
            }
            return newerAndroidVersion(installedVersion, release.getString("tag_name"), apkNames)
        } finally {
            connection.disconnect()
        }
    }
}

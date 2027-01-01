package app.writiq.live

import android.content.Context

internal fun Context.liveSuggestionsPreferences() = getSharedPreferences("live_suggestions", Context.MODE_PRIVATE)

internal const val FOCUSED_FIELD_CONSENT = "focused_field_consent"
private const val BLOCKED_APPS = "blocked_apps"

/** Apps where the writer turned Live Suggestions off. Writiq does not read fields in them. */
internal fun Context.blockedApps(): Set<String> =
    liveSuggestionsPreferences().getStringSet(BLOCKED_APPS, null).orEmpty().toSet()

internal fun Context.setAppBlocked(packageName: String, blocked: Boolean) {
    val apps = blockedApps()
    liveSuggestionsPreferences().edit()
        .putStringSet(BLOCKED_APPS, if (blocked) apps + packageName else apps - packageName).apply()
}

internal fun Context.appLabel(packageName: String): String = try {
    packageManager.getApplicationLabel(packageManager.getApplicationInfo(packageName, 0)).toString()
} catch (_: android.content.pm.PackageManager.NameNotFoundException) {
    packageName
}

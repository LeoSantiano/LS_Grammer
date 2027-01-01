package app.writiq.ui

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import android.widget.Toast
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.writiq.R
import app.writiq.live.LiveSuggestionsService
import app.writiq.live.liveSuggestionsPreferences

@Composable
fun LiveSuggestionsSetup(onClose: () -> Unit) {
    val context = LocalContext.current
    val component = ComponentName(context, LiveSuggestionsService::class.java)
    val manager = context.getSystemService(AccessibilityManager::class.java)
    val enabled = manager.getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        .any { ComponentName(it.resolveInfo.serviceInfo.packageName, it.resolveInfo.serviceInfo.name) == component }
    val preferences = context.liveSuggestionsPreferences()
    val consented = preferences.getBoolean("consent", false)
    val serviceLabel = stringResource(R.string.live_suggestions_label)

    AlertDialog(
        onDismissRequest = onClose,
        title = { Text("Live suggestions in other apps") },
        text = {
            Text(
                "Writiq uses Android Accessibility to read the text you type in the focused field of supported apps. " +
                    "It checks that text on this device and does not save or share it. " +
                    "Writiq skips password fields and changes text only when you tap Apply. " +
                    "To turn it on or off, choose $serviceLabel in Android Accessibility settings.",
            )
        },
        confirmButton = {
            Button(onClick = {
                val intent = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                if (context !is Activity) intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                try {
                    context.startActivity(intent)
                    preferences.edit().putBoolean("consent", true).apply()
                    onClose()
                } catch (_: ActivityNotFoundException) {
                    Toast.makeText(context, "Open Accessibility in Android Settings to manage Writiq.", Toast.LENGTH_LONG).show()
                }
            }) {
                Text(if (enabled && consented) "Open Accessibility settings" else "Agree and open settings")
            }
        },
        dismissButton = { TextButton(onClick = onClose) { Text("Close") } },
    )
}

package app.writiq.ui

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.writiq.R
import app.writiq.live.FOCUSED_FIELD_CONSENT
import app.writiq.live.LiveSuggestionsService
import app.writiq.live.appLabel
import app.writiq.live.blockedApps
import app.writiq.live.liveSuggestionsPreferences
import app.writiq.live.setAppBlocked

class LiveSuggestionsActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { WritiqTheme(window) { LiveSuggestionsSetup(::finish) } }
    }
}

@Composable
private fun LiveSuggestionsSetup(onClose: () -> Unit) {
    val context = LocalContext.current
    val component = ComponentName(context, LiveSuggestionsService::class.java)
    val manager = context.getSystemService(AccessibilityManager::class.java)
    val enabled = manager.getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        .any { ComponentName(it.resolveInfo.serviceInfo.packageName, it.resolveInfo.serviceInfo.name) == component }
    val preferences = context.liveSuggestionsPreferences()
    val consented = preferences.getBoolean(FOCUSED_FIELD_CONSENT, false)
    var blocked by remember { mutableStateOf(context.blockedApps()) }
    val serviceLabel = stringResource(R.string.live_suggestions_label)

    AlertDialog(
        onDismissRequest = onClose,
        title = { Text("Live suggestions in other apps") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                Text(
                    "Writiq uses Android Accessibility to read the text you type in the focused field of supported apps. " +
                        "It checks that text on this device and does not save or share it. " +
                        "Writiq skips password fields and changes text only when you tap Apply. " +
                        "To turn it on or off, choose $serviceLabel in Android Accessibility settings.",
                )
                if (blocked.isNotEmpty()) {
                    Text("Turned off in these apps", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 16.dp))
                    blocked.sortedBy { context.appLabel(it).lowercase() }.forEach { app ->
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(context.appLabel(app), Modifier.weight(1f))
                            TextButton(onClick = {
                                context.setAppBlocked(app, false)
                                blocked = context.blockedApps()
                            }) { Text("Turn on") }
                        }
                    }
                }
            }
        },
        confirmButton = {
            Button(onClick = {
                val intent = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                if (context !is Activity) intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                try {
                    context.startActivity(intent)
                    preferences.edit().putBoolean(FOCUSED_FIELD_CONSENT, true).apply()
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

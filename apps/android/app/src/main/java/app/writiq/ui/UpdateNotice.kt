package app.writiq.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

@Composable
internal fun UpdateNotice(version: String, onDismiss: () -> Unit) {
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 4.dp),
        shape = MaterialTheme.shapes.medium,
        color = colors.primaryContainer,
        contentColor = colors.onPrimaryContainer,
    ) {
        Column(Modifier.padding(start = 14.dp, end = 6.dp, top = 10.dp)) {
            Text("Writiq $version is available", style = MaterialTheme.typography.titleSmall)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                TextButton(onClick = onDismiss) { Text("Dismiss") }
                TextButton(onClick = { openRelease(context, version) }) { Text("View update") }
            }
        }
    }
}

@Composable
internal fun UpdateSettings(updates: AndroidUpdates) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    Row(
        modifier = Modifier.fillMaxWidth().toggleable(
            value = updates.automatic,
            role = Role.Switch,
            onValueChange = { enabled ->
                updates.setAutomaticChecks(enabled)
                if (enabled) scope.launch { updates.check() }
            },
        ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f).padding(end = 12.dp)) {
            Text("Automatically check for updates")
            Hint("Checks GitHub when you open Writiq.")
        }
        Switch(checked = updates.automatic, onCheckedChange = null)
    }
    OutlinedButton(
        onClick = { scope.launch { updates.check(manual = true) } },
        enabled = updates.status != AndroidUpdates.Status.Checking,
        modifier = Modifier.padding(top = 8.dp),
    ) {
        Text(if (updates.status == AndroidUpdates.Status.Checking) "Checking…" else "Check for updates")
    }
    when (updates.status) {
        AndroidUpdates.Status.NoUpdate -> Hint("No newer Android release is available.")
        AndroidUpdates.Status.Failed -> Hint("Couldn't check for updates. Try again when you're online.")
        else -> Unit
    }
    updates.available?.let { version ->
        TextButton(onClick = { openRelease(context, version) }) { Text("View Writiq $version update") }
    }
}

private fun openRelease(context: Context, version: String) {
    try {
        context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(releasePage(version))))
    } catch (_: ActivityNotFoundException) {
        Toast.makeText(context, "No browser is available to open the update.", Toast.LENGTH_SHORT).show()
    }
}

package app.writiq.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

@Composable
internal fun UpdateNotice(updates: AndroidUpdates, version: String, onDismiss: () -> Unit, onUpdate: (String) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 4.dp),
        shape = MaterialTheme.shapes.medium,
        color = colors.primaryContainer,
        contentColor = colors.onPrimaryContainer,
    ) {
        Column(Modifier.padding(horizontal = 14.dp, vertical = 10.dp)) {
            UpdateOffer(updates, version, onUpdate = onUpdate, onDismiss = onDismiss)
        }
    }
}

@Composable
internal fun UpdateSettings(updates: AndroidUpdates, onUpdate: (String) -> Unit) {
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
    Hint("Installed version ${updates.installedVersion}", Modifier.padding(top = 8.dp))
    OutlinedButton(
        onClick = { scope.launch { updates.check(manual = true) } },
        enabled = updates.status != AndroidUpdates.Status.Checking && updates.downloadPercent == null,
        modifier = Modifier.padding(top = 8.dp),
    ) {
        Text(if (updates.status == AndroidUpdates.Status.Checking) "Checking…" else "Check for updates")
    }
    when (updates.status) {
        AndroidUpdates.Status.NoUpdate -> Hint("No newer Android release is available.")
        AndroidUpdates.Status.Failed -> Hint("Couldn't check for updates. Try again when you're online.")
        else -> Unit
    }
    updates.available?.let { version -> UpdateOffer(updates, version, onUpdate = onUpdate) }
    if (updates.available == null) updates.downloadMessage?.let { Hint(it) }
}

@Composable
private fun UpdateOffer(updates: AndroidUpdates, version: String, onUpdate: (String) -> Unit, onDismiss: (() -> Unit)? = null) {
    Text("A newer Writiq version is available", style = MaterialTheme.typography.titleSmall)
    if (onDismiss != null) Hint("Installed version ${updates.installedVersion}")
    Hint("New version $version")
    val progress = updates.downloadPercent
    if (progress != null) {
        if (progress == 100) {
            Hint("Verifying update…")
        } else {
            Hint("Downloading update… $progress%")
            LinearProgressIndicator(progress = { progress / 100f }, modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp))
        }
    }
    updates.downloadMessage?.let { Hint(it) }
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
        if (onDismiss != null && progress == null) TextButton(onClick = onDismiss) { Text("Dismiss") }
        TextButton(onClick = { onUpdate(version) }, enabled = progress == null) {
            Text(if (updates.readyVersion == version) "Install update" else "Download and install")
        }
    }
}

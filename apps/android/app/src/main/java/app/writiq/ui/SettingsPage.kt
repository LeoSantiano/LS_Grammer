package app.writiq.ui

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings as SystemSettings
import android.view.inputmethod.InputMethodManager
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import app.writiq.keyboard.KeyboardService
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.booleanResource
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.writiq.R
import app.writiq.engine.ModelInfo
import app.writiq.engine.Writiq
import java.util.Locale

private val STRICTNESS = listOf(
    Triple("relaxed", "Mistakes only", "Spelling, grammar and punctuation."),
    Triple("balanced", "Mistakes and clarity", "Adds the wording advice that helps most often."),
    Triple("thorough", "Everything", "Includes style preferences you may or may not want."),
)

private fun gb(bytes: Long) = if (bytes >= 1_000_000_000) String.format(Locale.US, "%.1f GB", bytes / 1e9) else "${bytes / 1_000_000} MB"

/** Opens the setup screen in src/live. Callers check `live_suggestions_available` first. */
internal fun openLiveSuggestionsSetup(context: Context) {
    context.startActivity(Intent().setClassName(context, "app.writiq.ui.LiveSuggestionsActivity"))
}

private fun open(context: Context, intent: Intent) {
    try {
        context.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    } catch (_: Exception) {
        context.startActivity(Intent(SystemSettings.ACTION_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }
}

@Composable
internal fun SettingsPage(updates: AndroidUpdates, onUpdate: (String) -> Unit, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val s by Writiq.settings.collectAsState()
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    Surface(Modifier.fillMaxSize(), color = colors.background) {
        Column(Modifier.statusBarsPadding()) {
            Row(Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 6.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("Settings", style = Heading.copy(fontSize = MaterialTheme.typography.headlineSmall.fontSize), modifier = Modifier.weight(1f))
                TextButton(onClick = onClose) { Text("Done") }
            }
            Column(
                Modifier
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 32.dp)
                    .widthIn(max = 640.dp),
            ) {
                SectionTitle("Your English")
                Hint("Spelling and expressions of your English are always accepted.")
                Spacer(Modifier.height(4.dp))
                Writiq.VARIETIES.forEach { (code, name) ->
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .selectable(selected = s.variety == code, role = Role.RadioButton) { Writiq.update { it.copy(variety = code) } }
                            .padding(vertical = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        RadioButton(selected = s.variety == code, onClick = null)
                        Spacer(Modifier.width(10.dp))
                        Text(name, style = MaterialTheme.typography.bodyLarge)
                    }
                }

                SectionTitle("Readers")
                Row(
                    Modifier
                        .fillMaxWidth()
                        .toggleable(value = s.audience == "global", role = Role.Switch) { on -> Writiq.update { it.copy(audience = if (on) "global" else "local") } },
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text("Writing for readers worldwide", style = MaterialTheme.typography.bodyLarge)
                        Hint("Point out expressions that readers outside your region may not know. Expressions from your own English are never treated as mistakes.")
                    }
                    Spacer(Modifier.width(12.dp))
                    Switch(checked = s.audience == "global", onCheckedChange = null)
                }

                SectionTitle("How much advice")
                STRICTNESS.forEach { (key, label, hint) ->
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .selectable(selected = s.strictness == key, role = Role.RadioButton) { Writiq.update { it.copy(strictness = key) } }
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        RadioButton(selected = s.strictness == key, onClick = null)
                        Spacer(Modifier.width(10.dp))
                        Column {
                            Text(label, style = MaterialTheme.typography.bodyLarge)
                            Hint(hint)
                        }
                    }
                }

                SectionTitle("Personal dictionary")
                if (s.personalWords.isEmpty()) {
                    Hint("Words you add are never marked as mistakes. Add one from any spelling suggestion.")
                } else {
                    s.personalWords.sortedBy { it.lowercase() }.forEach { w ->
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(w, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
                            IconButton(onClick = { Writiq.update { it.copy(personalWords = it.personalWords - w) } }) {
                                Icon(painterResource(R.drawable.ic_close), contentDescription = "Remove $w")
                            }
                        }
                    }
                }
                if (s.ignored.isNotEmpty()) {
                    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(top = 6.dp)) {
                        Hint("${s.ignored.size} ignored ${if (s.ignored.size == 1) "suggestion" else "suggestions"}", Modifier.weight(1f))
                        TextButton(onClick = { Writiq.update { it.copy(ignored = emptySet()) } }) { Text("Show them again") }
                    }
                }

                SectionTitle("Advanced AI")
                AdvancedAi(s.advancedAi, s.model)

                SectionTitle("Writiq keyboard")
                KeyboardSettings()

                SectionTitle("Writiq in other apps")
                if (booleanResource(R.bool.live_suggestions_available)) {
                    Text("Live suggestions", style = MaterialTheme.typography.titleSmall)
                    Hint("See and apply corrections in supported apps while using your current keyboard.")
                    OutlinedButton(onClick = { openLiveSuggestionsSetup(context) }, modifier = Modifier.padding(vertical = 8.dp)) {
                        Text("Manage live suggestions")
                    }
                }
                Text("Fix with Writiq", style = MaterialTheme.typography.titleSmall)
                Hint("Select text in any app, then choose Fix with Writiq from the menu (it may be under ⋮). Corrections go straight back into the app when it allows editing.")
                Spacer(Modifier.height(10.dp))
                Text("Share to Writiq", style = MaterialTheme.typography.titleSmall)
                Hint("Share text from any app to open it here.")
                Spacer(Modifier.height(10.dp))
                Text("Spell checker", style = MaterialTheme.typography.titleSmall)
                Hint("Writiq can underline mistakes as you type in apps that use Android's spell checker. Choose Writiq under System, Languages, Spell checker. Some keyboards, including Gboard, use their own checker instead.")
                OutlinedButton(onClick = { open(context, Intent(SystemSettings.ACTION_INPUT_METHOD_SETTINGS)) }, modifier = Modifier.padding(top = 8.dp)) {
                    Text("Open language and input settings")
                }

                SectionTitle("Privacy")
                Hint("Everything you write is checked on this phone. Writiq connects to GitHub for update checks and downloads AI models when you ask. Writiq has no account, analytics or tracking.")

                if (updates.supportsPublicUpdates) {
                    SectionTitle("App updates")
                    UpdateSettings(updates, onUpdate)
                }

                SectionTitle("About")
                Hint("Writiq ${updates.installedVersion}. Free and open source under the Apache License 2.0. Local AI runs on llama.cpp.")
                TextButton(onClick = { open(context, Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/LeoSantiano/LS_Grammer"))) }) {
                    Text("Source code and licences")
                }
            }
        }
    }
}

@Composable
private fun AdvancedAi(enabled: Boolean, chosenId: String?) {
    LaunchedEffect(enabled) { if (enabled) AiState.refresh() }
    val status = AiState.status
    val setEnabled: (Boolean) -> Unit = { optedIn ->
        Writiq.update { it.copy(advancedAi = optedIn) }
        if (!optedIn) {
            AiState.downloads.keys.toList().forEach(AiState::cancel)
            Writiq.unloadModel()
        }
    }
    Row(
        Modifier.fillMaxWidth().toggleable(value = enabled, role = Role.Switch, onValueChange = setEnabled),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text("Enable Advanced AI", Modifier.weight(1f))
        Switch(checked = enabled, onCheckedChange = null)
    }
    Hint("Optional on-device rewrites, tone changes and translation. Choose a model below after enabling. Keyboard suggestions and writing checks work offline without a download.")
    if (!enabled) return
    Spacer(Modifier.height(8.dp))
    if (status == null) {
        Hint("Loading…")
        return
    }
    if (!status.supported) {
        Hint(status.reason ?: "Local AI isn't available on this device.")
        return
    }
    val chosen = AiState.chosen()
    val suggested = AiState.suggested()
    status.models.sortedBy { it.sizeBytes }.forEach { m ->
        ModelRow(m, inUse = m.installed && chosen?.id == m.id, suggested = suggested?.id == m.id && !m.installed, ramGb = status.ramGb)
    }
    Spacer(Modifier.height(6.dp))
    Hint("Models download from Hugging Face and are verified before use. Downloads continue in the background. Tap Download again to resume an interrupted transfer.")
    if (chosenId != null && status.models.none { it.id == chosenId && it.installed }) {
        Hint("The model you chose isn't installed any more.", Modifier.padding(top = 6.dp))
    }
}

@Composable
private fun KeyboardSettings() {
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences(KeyboardService.PREFS, Context.MODE_PRIVATE) }
    val imm = remember { context.getSystemService(InputMethodManager::class.java) }
    var enabled by remember { mutableStateOf(false) }
    var autocorrect by remember { mutableStateOf(prefs.getBoolean(KeyboardService.KEY_AUTOCORRECT, true)) }
    var haptics by remember { mutableStateOf(prefs.getBoolean(KeyboardService.KEY_HAPTICS, true)) }
    var learn by remember { mutableStateOf(prefs.getBoolean(KeyboardService.KEY_LEARN, true)) }
    var cleared by remember { mutableStateOf(false) }
    // Re-read whether the keyboard is turned on whenever Settings comes back into view.
    val lifecycle = androidx.lifecycle.compose.LocalLifecycleOwner.current
    DisposableEffect(lifecycle) {
        val observer = androidx.lifecycle.LifecycleEventObserver { _, e ->
            if (e == androidx.lifecycle.Lifecycle.Event.ON_RESUME) {
                enabled = imm?.enabledInputMethodList?.any { it.packageName == context.packageName } == true
            }
        }
        lifecycle.lifecycle.addObserver(observer)
        onDispose { lifecycle.lifecycle.removeObserver(observer) }
    }
    Hint("Word predictions, autocorrect and grammar fixes as you type, in every app. Runs on this phone; password, email and PIN fields get plain keys only.")
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
        if (!enabled) {
            Button(onClick = { open(context, Intent(SystemSettings.ACTION_INPUT_METHOD_SETTINGS)) }) { Text("Turn on") }
        } else {
            Button(onClick = { imm?.showInputMethodPicker() }) { Text("Switch keyboard") }
        }
    }
    if (enabled) Hint("The Writiq keyboard is turned on. Use Switch keyboard, or the keyboard icon while typing, to choose it.", Modifier.padding(top = 4.dp))
    @Composable
    fun toggle(title: String, hint: String, value: Boolean, onChange: (Boolean) -> Unit) {
        Row(
            Modifier.fillMaxWidth().toggleable(value = value, role = Role.Switch, onValueChange = onChange).padding(vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(title, style = MaterialTheme.typography.bodyLarge)
                Hint(hint)
            }
            Spacer(Modifier.width(12.dp))
            Switch(checked = value, onCheckedChange = null)
        }
    }
    toggle("Autocorrect", "Space fixes a clear misspelling. Delete right after puts your word back.", autocorrect) {
        autocorrect = it
        prefs.edit().putBoolean(KeyboardService.KEY_AUTOCORRECT, it).apply()
    }
    toggle("Vibrate on keypress", "Uses your phone's touch feedback setting.", haptics) {
        haptics = it
        prefs.edit().putBoolean(KeyboardService.KEY_HAPTICS, it).apply()
    }
    toggle("Learn my words", "Remember words you type often, on this phone only. Never in private fields or incognito tabs.", learn) {
        learn = it
        prefs.edit().putBoolean(KeyboardService.KEY_LEARN, it).apply()
    }
    TextButton(onClick = { KeyboardService.clearLearned(context); cleared = true }) {
        Text(if (cleared) "Learned words cleared" else "Clear learned words")
    }
}

@Composable
private fun ModelRow(m: ModelInfo, inUse: Boolean, suggested: Boolean, ramGb: Double?) {
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    val download = AiState.downloads[m.id]
    val error = AiState.errors[m.id]
    val fits = AiState.fits(m)
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = colors.surface,
        border = BorderStroke(if (inUse) 2.dp else 1.dp, if (inUse) colors.primary else colors.outline),
        modifier = Modifier.fillMaxWidth().padding(vertical = 5.dp),
    ) {
        Column(Modifier.padding(14.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(m.name, style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold), modifier = Modifier.weight(1f))
                Text(gb(m.sizeBytes), style = MaterialTheme.typography.labelLarge, color = colors.onSurfaceVariant)
            }
            Hint(m.summary)
            when {
                inUse -> Text("In use", style = MaterialTheme.typography.labelLarge, color = colors.primary, modifier = Modifier.padding(top = 4.dp))
                suggested -> Text("Suggested for this phone", style = MaterialTheme.typography.labelLarge, color = colors.secondary, modifier = Modifier.padding(top = 4.dp))
            }
            if (!fits && !m.installed) {
                Text(
                    "Needs about ${m.minRamGb} GB of memory${ramGb?.let { String.format(Locale.US, "; this phone has %.0f GB", it) } ?: ""}. It may be slow or close other apps.",
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.error,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
            if (download != null) {
                Spacer(Modifier.height(8.dp))
                val fraction = if (download.total > 0) download.received.toFloat() / download.total else 0f
                if (download.total > 0) LinearProgressIndicator(progress = { fraction }, modifier = Modifier.fillMaxWidth())
                else LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Hint(
                        when (download.stage) {
                            "verifying" -> "Checking the file…"
                            "starting" -> "Connecting…"
                            else -> if (download.total > 0) "${gb(download.received)} of ${gb(download.total)}" else "Downloading…"
                        },
                        Modifier.weight(1f),
                    )
                    TextButton(onClick = { AiState.cancel(m.id) }) { Text("Cancel") }
                }
            } else {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
                    if (m.installed) {
                        if (!inUse) Button(onClick = { AiState.use(m.id) }) { Text("Use") }
                        OutlinedButton(onClick = { AiState.remove(m.id) }) { Text("Remove") }
                    } else {
                        Button(onClick = { AiState.download(context, m.id) }) { Text("Download") }
                    }
                }
            }
            if (error != null) Text(error, style = MaterialTheme.typography.bodySmall, color = colors.error, modifier = Modifier.padding(top = 6.dp))
            Text("${m.parameters} parameters, ${m.license}", style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant, modifier = Modifier.padding(top = 6.dp))
        }
    }
}

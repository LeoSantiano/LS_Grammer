package app.writiq.ui

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import app.writiq.R
import app.writiq.engine.AiStatus
import app.writiq.engine.FactReport
import app.writiq.engine.ModelInfo
import app.writiq.engine.Rewrite
import app.writiq.engine.Segment
import app.writiq.engine.Writiq
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import org.json.JSONObject

private const val DEFAULT_MODEL_ID = "qwen3.5-2b"

/**
 * Local AI for the whole process: which models are installed and the downloads in flight. It
 * outlives screens, so a download keeps going while the writer moves around the app.
 */
object AiState {
    data class Download(val received: Long, val total: Long, val stage: String)

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val cancelled = mutableSetOf<String>()

    var status by mutableStateOf<AiStatus?>(null)
        private set
    val downloads = mutableStateMapOf<String, Download>()
    val errors = mutableStateMapOf<String, String>()
    var defaultDownloadAttempted by mutableStateOf(false)
        private set

    fun refresh() {
        scope.launch {
            status = try {
                Writiq.aiStatus()
            } catch (e: Exception) {
                null
            }
        }
    }

    fun fits(m: ModelInfo): Boolean {
        val ram = status?.ramGb ?: return true
        return m.minRamGb <= ram + 0.5
    }

    /** The model rewrites use: the writer's choice if installed, otherwise the first installed. */
    fun chosen(): ModelInfo? {
        val installed = status?.models?.filter { it.installed } ?: return null
        return installed.firstOrNull { it.id == Writiq.settings.value.model } ?: installed.firstOrNull()
    }

    /** Suggest the smallest download that fits this phone. */
    fun suggested(): ModelInfo? {
        val models = status?.models ?: return null
        return models.filter { fits(it) }.minByOrNull { it.sizeBytes }
    }

    fun prepareDefaultModel() {
        val settings = Writiq.settings.value
        val available = status ?: return
        if (!settings.advancedAi || settings.defaultAiSetupDone || defaultDownloadAttempted || !available.supported) return
        if (available.models.any { it.installed }) {
            Writiq.update { it.copy(defaultAiSetupDone = true) }
            return
        }
        val model = available.models.firstOrNull { it.id == DEFAULT_MODEL_ID && fits(it) } ?: return
        if (downloads.isNotEmpty()) return
        defaultDownloadAttempted = true
        download(model.id)
    }

    fun download(id: String) {
        if (!Writiq.settings.value.advancedAi || id in downloads) return
        errors.remove(id)
        cancelled.remove(id)
        downloads[id] = Download(0, 0, "starting")
        scope.launch {
            var last = 0L
            try {
                Writiq.download(id) { received, total, stage ->
                    val now = SystemClock.elapsedRealtime()
                    if (now - last >= 200 || stage != "downloading") {
                        last = now
                        scope.launch { if (id in downloads) downloads[id] = Download(received, total, stage) }
                    }
                }
                Writiq.update { it.copy(model = it.model ?: id, defaultAiSetupDone = true) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (!cancelled.remove(id)) errors[id] = e.message ?: "The download stopped."
            } finally {
                downloads.remove(id)
                refresh()
            }
        }
    }

    fun cancel(id: String) {
        if (id == DEFAULT_MODEL_ID) Writiq.update { it.copy(defaultAiSetupDone = true) }
        cancelled.add(id)
        Writiq.cancelDownload(id)
    }

    fun remove(id: String) {
        scope.launch {
            try {
                Writiq.removeModel(id)
            } catch (e: Exception) {
                errors[id] = e.message ?: "Couldn't remove the model."
            }
            refresh()
        }
    }

    fun use(id: String) = Writiq.update { it.copy(model = id) }
}

@Composable
internal fun DefaultAiDownloadNotice(modifier: Modifier = Modifier) {
    if (!AiState.defaultDownloadAttempted) return
    val download = AiState.downloads[DEFAULT_MODEL_ID]
    val error = AiState.errors[DEFAULT_MODEL_ID]
    if (download == null && error == null) return
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (download != null) {
            Text("Downloading Advanced AI for better rewrites", style = MaterialTheme.typography.titleSmall)
            Hint("Hang tight. You can keep writing while the 1.2 GB model downloads.")
            if (download.total > 0) {
                val progress = (download.received.toDouble() / download.total).coerceIn(0.0, 1.0)
                LinearProgressIndicator(progress = { progress.toFloat() }, modifier = Modifier.fillMaxWidth())
                Hint(if (download.stage == "verifying") "Verifying the model…" else "${(progress * 100).toInt()}% downloaded")
            } else {
                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
            }
        } else {
            Hint("Advanced AI couldn’t finish downloading. Writing checks still work. Resume in Settings → Advanced AI.")
        }
    }
}

/** One rewrite: the text it started from, the model's output as it streams, and the review. */
class RewriteSession(
    val task: JSONObject,
    val title: String,
    val start: Int,
    val end: Int,
    val original: String,
    val model: ModelInfo,
) {
    val partial = MutableStateFlow("")
    var result by mutableStateOf<Rewrite?>(null)
    var segments by mutableStateOf<List<Segment>>(emptyList())
    var error by mutableStateOf<String?>(null)
    var running by mutableStateOf(false)
    private var job: Job? = null

    fun run(scope: CoroutineScope) {
        job?.cancel()
        result = null
        error = null
        partial.value = ""
        running = true
        job = scope.launch {
            try {
                val r = Writiq.rewrite(task, original, model) { partial.value = it }
                segments = if (r.replaces) Writiq.diff(r.original, r.output) else emptyList()
                result = r
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                error = e.message ?: "The model stopped unexpectedly."
            } finally {
                running = false
            }
        }
    }

    fun stop() {
        job?.cancel()
        Writiq.stopGeneration()
    }
}

private data class Action(val label: String, val hint: String, val task: () -> JSONObject)

private fun task(type: String) = JSONObject().put("type", type)

private val ACTIONS = listOf(
    Action("Fix grammar", "Correct mistakes and change nothing else") { task("fix") },
    Action("Improve", "Smoother and clearer, still in your voice") { task("improve") },
    Action("Paraphrase", "Same meaning, different words") { task("paraphrase") },
    Action("Shorten", "Say it in fewer words") { task("shorten") },
    Action("Simplify", "Plain English anyone can follow") { task("simplify") },
    Action("Expand", "More detail, without invented facts") { task("expand") },
    Action("Write in English", "From Hinglish, another language or rough notes") { task("toEnglish") },
    Action("Summarize", "The main points as a short list") { task("summarize").put("style", "bullets") },
)

private val TONES = listOf("Professional", "Friendly", "Confident", "Polite", "Formal", "Casual", "Empathetic", "Persuasive", "Neutral")

private val LANGUAGES = listOf("Hindi", "Bengali", "Tamil", "Telugu", "Marathi", "Spanish", "French", "German", "Portuguese", "Arabic", "Chinese", "Japanese")

/** What the writer can ask the local model to do with the selection or the whole text. */
@Composable
fun RewriteMenu(
    selectionWords: Int,
    modelName: String,
    onRun: (task: JSONObject, title: String) -> Unit,
    onDismiss: () -> Unit,
) {
    Sheet(onDismiss) {
        Text("Rewrite", style = Heading.copy(fontSize = MaterialTheme.typography.headlineSmall.fontSize))
        Hint(if (selectionWords > 0) "Your selection, $selectionWords ${if (selectionWords == 1) "word" else "words"}" else "The whole text")
        Spacer(Modifier.height(8.dp))
        var custom by remember { mutableStateOf("") }
        Column(Modifier.verticalScroll(rememberScrollState())) {
            ACTIONS.forEach { a ->
                Surface(onClick = { onRun(a.task(), a.label) }, shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(vertical = 10.dp, horizontal = 4.dp)) {
                        Text(a.label, style = MaterialTheme.typography.titleMedium)
                        Hint(a.hint)
                    }
                }
            }
            Text("Change the tone", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 14.dp, bottom = 8.dp))
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TONES.forEach { t -> Choice(t) { onRun(task("tone").put("tone", t.lowercase()), "Tone: $t") } }
            }
            Text("Translate into", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 16.dp, bottom = 8.dp))
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                LANGUAGES.forEach { l -> Choice(l) { onRun(task("translate").put("language", l), "Translate to $l") } }
            }
            Text("Your own instruction", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 16.dp, bottom = 4.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedTextField(
                    value = custom,
                    onValueChange = { custom = it },
                    placeholder = { Text("For example: make it sound less formal") },
                    modifier = Modifier.weight(1f),
                    singleLine = true,
                )
                Spacer(Modifier.width(8.dp))
                Button(enabled = custom.isNotBlank(), onClick = { onRun(task("custom").put("instruction", custom.trim()), "Your instruction") }) { Text("Run") }
            }
            Spacer(Modifier.height(10.dp))
            Hint("$modelName runs on this phone. Nothing you write leaves it.")
            Spacer(Modifier.height(8.dp))
        }
    }
}

private fun kindLabel(k: String) = when (k) {
    "number" -> "Number"
    "date" -> "Date"
    "link" -> "Link"
    "email" -> "E-mail"
    "handle" -> "Handle"
    "name" -> "Name"
    "quote" -> "Quotation"
    "code" -> "Code"
    else -> k
}

@Composable
private fun FactWarnings(report: FactReport) {
    val colors = MaterialTheme.colorScheme
    Surface(
        shape = RoundedCornerShape(14.dp),
        color = Marigold.copy(alpha = 0.14f),
        border = BorderStroke(1.dp, Marigold.copy(alpha = 0.5f)),
        modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp),
    ) {
        Column(Modifier.padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(painterResource(R.drawable.ic_shield), contentDescription = null, modifier = Modifier.size(18.dp), tint = colors.onSurface)
                Spacer(Modifier.width(6.dp))
                Text("Check these before you accept", style = MaterialTheme.typography.titleSmall)
            }
            Spacer(Modifier.height(4.dp))
            report.missing.forEach { f -> Text("${kindLabel(f.kind)} dropped: “${f.text}” is in your text but not in the rewrite.", style = MaterialTheme.typography.bodyMedium) }
            report.added.forEach { f -> Text("${kindLabel(f.kind)} added: “${f.text}” wasn't in your text.", style = MaterialTheme.typography.bodyMedium) }
            if (report.negationChanged) Text("Meaning: a “not” or “never” may have been lost.", style = MaterialTheme.typography.bodyMedium)
        }
    }
}

/** The model's output, compared word by word with the original, ready to apply or discard. */
@Composable
fun ReviewSheet(session: RewriteSession, onApply: (Rewrite) -> Unit, onCopy: (String) -> Unit, onRetry: () -> Unit, onClose: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val dark = isSystemInDarkTheme()
    val partial by session.partial.collectAsState()
    val close = {
        if (session.running) session.stop()
        onClose()
    }
    Sheet(onDismiss = close) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(session.title, style = Heading.copy(fontSize = MaterialTheme.typography.headlineSmall.fontSize))
                Hint("${session.model.name}, on this device")
            }
            IconButton(onClick = close) { Icon(painterResource(R.drawable.ic_close), contentDescription = "Close") }
        }
        Spacer(Modifier.height(10.dp))
        val result = session.result
        val error = session.error
        when {
            error != null -> {
                Text(error, color = colors.error, style = MaterialTheme.typography.bodyLarge)
                Spacer(Modifier.height(12.dp))
                OutlinedButton(onClick = onRetry) { Text("Try again") }
            }
            session.running || result == null -> {
                Hint(if (partial.isEmpty()) "Loading the model…" else "Writing…")
                Spacer(Modifier.height(6.dp))
                Column(Modifier.heightIn(max = 360.dp).verticalScroll(rememberScrollState())) {
                    Text(partial, style = EditorText.copy(fontSize = EditorText.fontSize * 0.94f), color = colors.onSurface)
                }
                Spacer(Modifier.height(12.dp))
                OutlinedButton(onClick = close) { Text("Stop") }
            }
            else -> {
                if (!result.facts.ok) FactWarnings(result.facts)
                val changes = session.segments.count { it.changed }
                Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
                    if (result.replaces) {
                        if (changes == 0) Hint("No changes suggested. Your text already reads well.", Modifier.padding(bottom = 8.dp))
                        val del = Pencils.color(app.writiq.engine.Category.Correctness, dark)
                        val ins = Pencils.color(app.writiq.engine.Category.Clarity, dark)
                        val text = buildAnnotatedString {
                            session.segments.forEach { s ->
                                if (!s.changed) {
                                    append(s.text)
                                } else {
                                    if (s.old.isNotEmpty()) withStyle(SpanStyle(color = del, textDecoration = TextDecoration.LineThrough)) { append(s.old) }
                                    if (s.old.isNotEmpty() && s.new.isNotEmpty()) append(" ")
                                    if (s.new.isNotEmpty()) withStyle(SpanStyle(color = ins, background = ins.copy(alpha = 0.12f), fontWeight = FontWeight.Medium)) { append(s.new) }
                                }
                            }
                        }
                        Text(text, style = EditorText.copy(fontSize = EditorText.fontSize * 0.94f), color = colors.onSurface)
                    } else {
                        Text(result.output, style = EditorText.copy(fontSize = EditorText.fontSize * 0.94f), color = colors.onSurface)
                    }
                }
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (result.replaces && changes > 0) Button(onClick = { onApply(result) }) { Text("Apply") }
                    OutlinedButton(onClick = { onCopy(result.output) }) { Text("Copy") }
                    TextButton(onClick = close) { Text(if (result.replaces && changes > 0) "Discard" else "Close") }
                }
            }
        }
    }
}

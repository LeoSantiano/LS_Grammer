package app.writiq.ui

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.writiq.R
import app.writiq.engine.Writiq

/**
 * "Fix with Writiq" in the text-selection menu of other apps. The selected text opens in a
 * panel over the app; corrections go back into it when the app allows editing, otherwise the
 * writer can copy the result.
 */
class ProcessTextActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        Writiq.init(this)
        val text = intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
        val readOnly = intent.getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false)
        val app = callingAppName()
        setContent {
            WritiqTheme {
                QuickFix(
                    initial = text,
                    readOnly = readOnly,
                    app = app,
                    onReplace = { result ->
                        setResult(RESULT_OK, Intent().putExtra(Intent.EXTRA_PROCESS_TEXT, result))
                        finish()
                    },
                    onClose = { finish() },
                )
            }
        }
    }

    @Suppress("DEPRECATION")
    private fun callingAppName(): String? = try {
        callingPackage?.let { packageManager.getApplicationLabel(packageManager.getApplicationInfo(it, 0)).toString() }
    } catch (_: Exception) {
        null
    }
}

private enum class QuickOverlay { Rewrite, Review }

@Composable
private fun QuickFix(initial: String, readOnly: Boolean, app: String?, onReplace: (String) -> Unit, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val colors = MaterialTheme.colorScheme
    val editor = remember { EditorState(scope, initial) }
    val settings by Writiq.settings.collectAsState()
    var overlay by remember { mutableStateOf<QuickOverlay?>(null) }
    var session by remember { mutableStateOf<RewriteSession?>(null) }
    var copied by remember { mutableStateOf(false) }

    LaunchedEffect(settings.variety, settings.audience, settings.strictness, settings.personalWords, settings.disabledRules, settings.ignored) {
        editor.schedule(0)
    }
    LaunchedEffect(Unit) { AiState.refresh() }

    Box(Modifier.fillMaxSize()) {
    Sheet(onDismiss = onClose) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Mark(28.dp)
            Spacer(Modifier.width(10.dp))
            Column(Modifier.weight(1f)) {
                Text("Fix with Writiq", style = Heading.copy(fontSize = 20.sp))
                Hint(if (app != null) "From $app, checked on this device" else "Checked on this device")
            }
            IconButton(onClick = onClose) { Icon(painterResource(R.drawable.ic_close), contentDescription = "Close without changes") }
        }
        Spacer(Modifier.size(10.dp))
        Surface(
            shape = RoundedCornerShape(16.dp),
            color = colors.background,
            modifier = Modifier.fillMaxWidth().weight(1f, fill = false),
        ) {
            Column(Modifier.heightIn(min = 96.dp).verticalScroll(rememberScrollState()).padding(14.dp)) {
                WritingSurface(editor, "Nothing was selected.", Modifier.fillMaxWidth())
            }
        }
        editor.active?.let { IssueCard(editor, it, Modifier.padding(top = 8.dp)) }
        Row(Modifier.fillMaxWidth().padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            CheckSummary(editor, Modifier.weight(1f, fill = false))
            Spacer(Modifier.weight(1f))
            if (editor.undo != null) {
                IconButton(onClick = { editor.undoLast() }) { Icon(painterResource(R.drawable.ic_undo), contentDescription = "Undo") }
            }
            val fixable = editor.fixable.size
            if (fixable > 0) FilledTonalButton(onClick = { editor.fixAll() }) { Text("Fix $fixable") }
        }
        Row(Modifier.fillMaxWidth().padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedButton(onClick = { overlay = QuickOverlay.Rewrite }, enabled = editor.text.isNotBlank()) {
                Icon(painterResource(R.drawable.ic_spark), contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text("Rewrite")
            }
            Spacer(Modifier.weight(1f))
            val changed = editor.text != initial
            if (!readOnly && changed) {
                Button(onClick = { onReplace(editor.text) }) { Text("Replace") }
            } else if (readOnly && changed) {
                Button(onClick = {
                    clipboard.setText(AnnotatedString(editor.text))
                    copied = true
                }) { Text(if (copied) "Copied" else "Copy text") }
            } else {
                Button(onClick = onClose) { Text("Done") }
            }
        }
    }

    when (overlay) {
        QuickOverlay.Rewrite -> {
            val sel = editor.value.selection
            val hasSelection = !sel.collapsed && editor.text.substring(sel.min, sel.max).isNotBlank()
            val words = if (hasSelection) editor.text.substring(sel.min, sel.max).trim().split(Regex("\\s+")).size else 0
            RewriteMenu(
                selectionWords = words,
                onRun = { task, title ->
                    AiState.chosen()?.let { model ->
                        val start = if (hasSelection) sel.min else 0
                        val end = if (hasSelection) sel.max else editor.text.length
                        val s = RewriteSession(task, title, start, end, editor.text.substring(start, end), model)
                        session = s
                        s.run(scope)
                        overlay = QuickOverlay.Review
                    }
                },
                onSetUp = {
                    context.startActivity(
                        Intent(context, MainActivity::class.java)
                            .putExtra(MainActivity.OPEN_SETTINGS, true)
                            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP),
                    )
                    onClose()
                },
                onDismiss = { overlay = null },
            )
        }
        QuickOverlay.Review -> session?.let { s ->
            ReviewSheet(
                session = s,
                onApply = { r ->
                    if (editor.text.length >= s.end && editor.text.substring(s.start, s.end) == s.original) {
                        editor.replace(s.start, s.end, r.output, s.title)
                    }
                    overlay = null
                },
                onCopy = { text -> clipboard.setText(AnnotatedString(text)) },
                onRetry = { s.run(scope) },
                onClose = { overlay = null },
            )
        }
        null -> Unit
    }
    }
}

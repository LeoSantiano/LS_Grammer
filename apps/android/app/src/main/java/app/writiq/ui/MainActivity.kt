package app.writiq.ui

import android.content.ComponentCallbacks2
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import app.writiq.R
import app.writiq.engine.Writiq
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    companion object {
        /** Opens Settings from the Writiq keyboard. */
        const val OPEN_SETTINGS = "app.writiq.OPEN_SETTINGS"
    }

    private val shared = MutableStateFlow<String?>(null)
    private val openSettings = MutableStateFlow(false)

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        Writiq.init(this)
        take(intent)
        setContent {
            val settings by Writiq.settings.collectAsState()
            val aiStatus = AiState.status
            LaunchedEffect(settings.advancedAi) { if (settings.advancedAi) AiState.refresh() }
            LaunchedEffect(settings.advancedAi, aiStatus) { AiState.prepareDefaultModel() }
            WritiqTheme(window, darkHeader = !settings.onboarded) {
                if (!settings.onboarded) {
                    Onboarding { variety -> Writiq.update { it.copy(variety = variety, onboarded = true) } }
                } else {
                    MainScreen(shared, { shared.value = null }, openSettings, { openSettings.value = false })
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    private fun take(intent: Intent?) {
        if (intent?.getBooleanExtra(OPEN_SETTINGS, false) == true) openSettings.value = true
        if (intent?.action == Intent.ACTION_SEND) {
            intent.getStringExtra(Intent.EXTRA_TEXT)?.takeIf { it.isNotBlank() }?.let { shared.value = it }
        }
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        // A loaded model holds a gigabyte or more; give it back when Android asks for memory.
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) Writiq.unloadModel()
    }
}

private enum class Overlay { Rewrite, Review, Settings }

@Composable
private fun MainScreen(shared: StateFlow<String?>, consumeShared: () -> Unit, openSettings: StateFlow<Boolean>, consumeOpenSettings: () -> Unit) {
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val density = LocalDensity.current
    val colors = MaterialTheme.colorScheme
    val editor = remember { EditorState(scope, Writiq.loadDraft() ?: SAMPLE_LETTER) }
    val updates = remember(context) { AndroidUpdates(context) }
    val installPermission = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        updates.permissionReturned(context)
    }
    val requestUpdate: (String) -> Unit = { version ->
        scope.launch {
            if (updates.download(version)) updates.install(context) { installPermission.launch(it) }
        }
    }
    val settings by Writiq.settings.collectAsState()
    val rewriteModel = if (settings.advancedAi) AiState.chosen() else null
    var overlay by remember { mutableStateOf<Overlay?>(null) }
    var session by remember { mutableStateOf<RewriteSession?>(null) }
    var moreOpen by remember { mutableStateOf(false) }
    var liveSetup by remember { mutableStateOf(false) }
    var toast by remember { mutableStateOf<String?>(null) }
    val scroll = rememberScrollState()
    val focus = remember { FocusRequester() }
    var viewport by remember { mutableIntStateOf(0) }
    val padTop = with(density) { 18.dp.toPx() }

    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { scope.launch { updates.check() } }
    // Re-check whenever the writer changes what Writiq should look for.
    LaunchedEffect(settings.variety, settings.audience, settings.strictness, settings.personalWords, settings.disabledRules, settings.ignored) {
        editor.schedule(0)
    }
    LaunchedEffect(editor) {
        snapshotFlow { editor.text }.collectLatest {
            delay(600)
            Writiq.saveDraft(it)
        }
    }
    val incoming by shared.collectAsState()
    LaunchedEffect(incoming) {
        incoming?.let {
            editor.setText(it, "Shared text")
            consumeShared()
        }
    }
    val settingsRequested by openSettings.collectAsState()
    LaunchedEffect(settingsRequested) {
        if (settingsRequested) {
            overlay = Overlay.Settings
            consumeOpenSettings()
        }
    }
    // Bring the suggestion being read into view.
    LaunchedEffect(editor.activeKey) {
        val i = editor.active ?: return@LaunchedEffect
        val l = editor.layout ?: return@LaunchedEffect
        if (i.end > l.layoutInput.text.length || i.start >= i.end) return@LaunchedEffect
        val top = l.getLineTop(l.getLineForOffset(i.start)) + padTop
        val bottom = l.getLineBottom(l.getLineForOffset(i.end - 1)) + padTop
        if (top < scroll.value || bottom > scroll.value + viewport) {
            scroll.animateScrollTo((top - viewport / 3f).toInt().coerceAtLeast(0))
        }
    }
    LaunchedEffect(toast) {
        if (toast != null) {
            delay(3200)
            toast = null
        }
    }

    fun share(text: String) {
        val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text)
        context.startActivity(Intent.createChooser(send, null))
    }

    Box(Modifier.fillMaxSize().background(colors.background)) {
        Column(Modifier.fillMaxSize().safeDrawingPadding()) {
            Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 4.dp, top = 4.dp, bottom = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                Mark(30.dp)
                Spacer(Modifier.width(10.dp))
                Text("Writiq", style = Heading.copy(fontSize = 22.sp), color = colors.onBackground, modifier = Modifier.weight(1f))
                IconButton(onClick = { share(editor.text) }, enabled = editor.text.isNotBlank()) {
                    Icon(painterResource(R.drawable.ic_share), contentDescription = "Share text")
                }
                IconButton(onClick = { overlay = Overlay.Settings }) {
                    Icon(painterResource(R.drawable.ic_tune), contentDescription = "Settings")
                }
                Box {
                    IconButton(onClick = { moreOpen = true }) { Icon(painterResource(R.drawable.ic_more), contentDescription = "More") }
                    DropdownMenu(expanded = moreOpen, onDismissRequest = { moreOpen = false }) {
                        DropdownMenuItem(text = { Text("Copy all text") }, onClick = {
                            moreOpen = false
                            clipboard.setText(AnnotatedString(editor.text))
                            toast = "Copied"
                        })
                        DropdownMenuItem(text = { Text("New draft") }, onClick = {
                            moreOpen = false
                            editor.setText("", "New draft")
                            focus.requestFocus()
                        })
                        DropdownMenuItem(text = { Text("Try the sample letter") }, onClick = {
                            moreOpen = false
                            editor.setText(SAMPLE_LETTER, "Sample letter")
                        })
                        DropdownMenuItem(text = { Text("Live suggestions in other apps") }, onClick = {
                            moreOpen = false
                            liveSetup = true
                        })
                    }
                }
            }

            if (settings.advancedAi) DefaultAiDownloadNotice(Modifier.padding(horizontal = 10.dp, vertical = 4.dp))
            updates.notice?.let { version ->
                UpdateNotice(updates, version, onDismiss = { updates.dismiss(version) }, onUpdate = requestUpdate)
            }

            Surface(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .padding(horizontal = 10.dp)
                    .onSizeChanged { viewport = it.height },
                shape = RoundedCornerShape(20.dp),
                color = colors.surface,
            ) {
                Column(
                    Modifier
                        .verticalScroll(scroll)
                        .pointerInput(Unit) { detectTapGestures { focus.requestFocus() } }
                        .padding(start = 20.dp, end = 20.dp, top = 18.dp, bottom = 24.dp),
                ) {
                    WritingSurface(
                        state = editor,
                        placeholder = "Write or paste something. Writiq checks it as you go.",
                        modifier = Modifier
                            .fillMaxWidth()
                            .widthIn(max = 720.dp)
                            .defaultMinSize(minHeight = 220.dp)
                            .focusRequester(focus),
                    )
                    Spacer(Modifier.height(18.dp))
                    Text(
                        if (editor.checkedOnce) "Checked on this device" else "Everything is checked on this device",
                        style = MaterialTheme.typography.labelMedium,
                        color = colors.onSurfaceVariant.copy(alpha = 0.8f),
                    )
                }
            }

            editor.active?.let { IssueCard(editor, it, Modifier.padding(start = 10.dp, end = 10.dp, top = 8.dp)) }

            Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                CheckSummary(editor, Modifier.weight(1f))
                if (editor.undo != null) {
                    IconButton(onClick = { editor.undoLast() }) {
                        Icon(painterResource(R.drawable.ic_undo), contentDescription = "Undo ${editor.undoLabel.lowercase()}")
                    }
                }
                val fixable = editor.fixable.size
                if (fixable > 0) {
                    FilledTonalButton(onClick = {
                        val n = editor.fixAll()
                        toast = "Fixed $n ${if (n == 1) "mistake" else "mistakes"}"
                    }) { Text("Fix $fixable") }
                }
                if (rewriteModel != null) {
                    if (fixable > 0) Spacer(Modifier.width(8.dp))
                    Button(onClick = { overlay = Overlay.Rewrite }, enabled = editor.text.isNotBlank()) {
                        Icon(painterResource(R.drawable.ic_spark), contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Rewrite")
                    }
                }
            }
        }

        toast?.let { message ->
            Surface(
                modifier = Modifier.align(Alignment.BottomCenter).safeDrawingPadding().padding(bottom = 76.dp),
                shape = RoundedCornerShape(12.dp),
                color = colors.onSurface,
                contentColor = colors.surface,
            ) {
                Text(message, modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp), style = MaterialTheme.typography.bodyMedium)
            }
        }

        if (liveSetup) LiveSuggestionsSetup { liveSetup = false }

        when (overlay) {
            Overlay.Rewrite -> rewriteModel?.let { model ->
                val sel = editor.value.selection
                val hasSelection = !sel.collapsed && editor.text.substring(sel.min, sel.max).isNotBlank()
                val words = if (hasSelection) editor.text.substring(sel.min, sel.max).trim().split(Regex("\\s+")).size else 0
                RewriteMenu(
                    selectionWords = words,
                    modelName = model.name,
                    onRun = { task, title ->
                        val start = if (hasSelection) sel.min else 0
                        val end = if (hasSelection) sel.max else editor.text.length
                        val s = RewriteSession(task, title, start, end, editor.text.substring(start, end), model)
                        session = s
                        s.run(scope)
                        overlay = Overlay.Review
                    },
                    onDismiss = { overlay = null },
                )
            }
            Overlay.Review -> session?.let { s ->
                ReviewSheet(
                    session = s,
                    onApply = { r ->
                        if (editor.text.length >= s.end && editor.text.substring(s.start, s.end) == s.original) {
                            editor.replace(s.start, s.end, r.output, s.title)
                            toast = "Applied. Use undo to go back."
                        } else {
                            toast = "The text changed, so the rewrite wasn't applied."
                        }
                        overlay = null
                    },
                    onCopy = { text ->
                        clipboard.setText(AnnotatedString(text))
                        toast = "Copied"
                    },
                    onRetry = { s.run(scope) },
                    onClose = { overlay = null },
                )
            }
            Overlay.Settings -> SettingsPage(updates, requestUpdate) { overlay = null }
            null -> Unit
        }
    }
}

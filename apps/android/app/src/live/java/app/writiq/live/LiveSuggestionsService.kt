package app.writiq.live

import android.accessibilityservice.AccessibilityService
import android.content.res.Configuration
import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo as Node
import android.view.accessibility.AccessibilityWindowInfo
import android.widget.Toast
import app.writiq.engine.Issue
import app.writiq.engine.Writiq
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Checks the focused editor exposed by Android, independently of the active input method. */
class LiveSuggestionsService : AccessibilityService() {
    private data class Field(val node: Node, val text: String, val formatted: Boolean, val bounds: Rect, val available: Rect)

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val popup by lazy { SuggestionPopup(this) }
    private var target: Node? = null
    private var checkedText: String? = null
    private var pending: Job? = null
    private var issues = emptyList<Issue>()
    private val dismissed = mutableSetOf<String>()
    private var reviewing = false

    override fun onServiceConnected() {
        Writiq.init(this)
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent) {
        val typing = event.eventType == AccessibilityEvent.TYPE_VIEW_TEXT_CHANGED
        if (!typing && target == null) return
        val source = if (typing) event.source else null
        val field = focusedField { it == target || it == source } ?: return clear()
        if (field.node != target) {
            clear()
            target = field.node
        }
        if (source == field.node) {
            schedule(field.text)
        } else if (checkedText == field.text) {
            render(field)
        } else {
            popup.hide()
        }
    }

    private fun focusedField(acceptNode: (Node) -> Boolean): Field? {
        if (!liveSuggestionsPreferences().getBoolean(FOCUSED_FIELD_CONSENT, false)) return null
        val windows = windows
        val keyboard = windows.firstOrNull { it.type == AccessibilityWindowInfo.TYPE_INPUT_METHOD } ?: return null
        val host = windows.firstOrNull { it.isFocused && it.type == AccessibilityWindowInfo.TYPE_APPLICATION }
            ?: return null
        val node = host.root?.findFocus(Node.FOCUS_INPUT) ?: return null
        if (!acceptNode(node) || !node.isFocused || !node.isVisibleToUser || !node.isEditable || node.isPassword ||
            node.packageName == packageName || node.packageName == "com.android.settings" ||
            node.packageName?.toString() in blockedApps() ||
            (Build.VERSION.SDK_INT >= 34 && node.isAccessibilityDataSensitive) ||
            node.actionList.none { it.id == Node.ACTION_SET_TEXT } ||
            !supportsWritingSuggestions(node.inputType)
        ) return null

        val available = Rect().also(host::getBoundsInScreen)
        val keyboardBounds = Rect().also(keyboard::getBoundsInScreen)
        if (Rect.intersects(available, keyboardBounds)) available.bottom = keyboardBounds.top
        val bounds = Rect().also(node::getBoundsInScreen)
        if (!bounds.intersect(available) || node.isShowingHintText) return null
        val text = node.text ?: return null
        if (text.length !in 3..4000 || text.isBlank()) return null
        return Field(node, text.toString(), hasFormatting(text), bounds, available)
    }

    private fun schedule(text: String) {
        pending?.cancel()
        checkedText = null
        issues = emptyList()
        reviewing = false
        popup.hide()
        val expected = target
        pending = scope.launch {
            delay(350)
            val field = focusedField { it == expected } ?: return@launch clear()
            if (field.text != text) return@launch clear()
            val result = try {
                Writiq.check(text)
            } catch (e: CancellationException) {
                throw e
            } catch (_: RuntimeException) {
                return@launch clear()
            }
            val current = focusedField { it == expected } ?: return@launch clear()
            if (current.text != text) return@launch clear()
            checkedText = text
            issues = result.issues.filter { issue ->
                issue.replacements.isNotEmpty() && issue.matches(text) && issue.id !in dismissed
            }.sortedWith(compareBy<Issue> { it.category.ordinal }.thenBy { it.start })
            render(current)
        }
    }

    private fun render(field: Field) {
        val issue = issues.firstOrNull() ?: return popup.hide()
        popup.show(
            available = field.available,
            anchor = field.bounds,
            count = issues.size,
            issue = issue.takeIf { reviewing },
            onToggle = { withCurrentField { current -> reviewing = !reviewing; render(current) } },
            onDismiss = {
                withCurrentField { current ->
                    // Skipping a word skips it throughout this field, wherever later edits move it.
                    dismissed += issue.id
                    issues = issues.filter { it.id != issue.id }
                    if (issues.isEmpty()) reviewing = false
                    render(current)
                }
            },
            onBlockApp = { withCurrentField(::blockApp) },
            onApply = { withCurrentField { current -> apply(current, issue) } },
        )
    }

    private fun withCurrentField(action: (Field) -> Unit) {
        val field = focusedField { it == target } ?: return clear()
        if (field.text != checkedText) return clear()
        action(field)
    }

    private fun apply(field: Field, issue: Issue) {
        val node = field.node
        // The node may be a cached copy: read the app's current text before replacing all of it.
        if (!node.refresh() || node.text?.toString() != field.text) return clear()
        if (field.formatted) return offerSelection(field, issue)
        val edit = liveEdit(field.text, issue, node.textSelectionStart, node.textSelectionEnd) ?: return clear()
        val accepted = node.performAction(Node.ACTION_SET_TEXT, Bundle().apply {
            putCharSequence(Node.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, edit.text)
        })
        if (!accepted) return rejected()
        confirm(field.text, edit)
    }

    /** Apps can report success and keep the old text, so read the field back before moving on. */
    private fun confirm(before: String, edit: LiveEdit) {
        pending?.cancel()
        checkedText = null
        issues = emptyList()
        popup.hide()
        val expected = target
        pending = scope.launch {
            repeat(8) {
                delay(75)
                expected?.refresh()
                val field = focusedField { it == expected } ?: return@launch clear()
                when (applyResult(before, edit.text, field.text)) {
                    ApplyResult.Waiting -> Unit
                    ApplyResult.Applied -> {
                        select(field.node, edit.selectionStart, edit.selectionEnd)
                        return@launch schedule(field.text)
                    }
                    // The writer kept typing or the app adjusted the text: check what is there now.
                    ApplyResult.Changed -> return@launch schedule(field.text)
                }
            }
            rejected()
        }
    }

    private fun rejected() {
        clear()
        Toast.makeText(this, "This app did not accept the correction. Your text is unchanged.", Toast.LENGTH_SHORT).show()
    }

    /** Formatted text: select the words, so Fix with Writiq can replace only those and keep the rest. */
    private fun offerSelection(field: Field, issue: Issue) {
        if (!issue.matches(field.text)) return clear()
        val selected = select(field.node, issue.start, issue.end)
        popup.hide()
        reviewing = false
        Toast.makeText(
            this,
            if (selected) "To keep the formatting, choose Fix with Writiq for the selected text."
            else "To keep the formatting, select “${issue.original.trim()}” and choose Fix with Writiq.",
            Toast.LENGTH_LONG,
        ).show()
    }

    private fun select(node: Node, start: Int, end: Int) = node.performAction(Node.ACTION_SET_SELECTION, Bundle().apply {
        putInt(Node.ACTION_ARGUMENT_SELECTION_START_INT, start)
        putInt(Node.ACTION_ARGUMENT_SELECTION_END_INT, end)
    })

    private fun blockApp(field: Field) {
        val app = field.node.packageName?.toString() ?: return
        setAppBlocked(app, true)
        clear()
        Toast.makeText(this, "Live suggestions are off in ${appLabel(app)}. Turn them on again in Writiq.", Toast.LENGTH_LONG).show()
    }

    private fun clear() {
        pending?.cancel()
        pending = null
        target = null
        checkedText = null
        issues = emptyList()
        dismissed.clear()
        reviewing = false
        popup.hide()
    }

    override fun onInterrupt() = clear()

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        popup.hide()
        if (checkedText != null) withCurrentField(::render)
    }

    override fun onDestroy() {
        clear()
        scope.cancel()
        super.onDestroy()
    }
}

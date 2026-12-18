package app.writiq.live

import android.accessibilityservice.AccessibilityService
import android.content.Context
import android.content.res.Configuration
import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.text.InputType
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

internal fun Context.liveSuggestionsPreferences() = getSharedPreferences("live_suggestions", Context.MODE_PRIVATE)

/** Checks the focused editor exposed by Android, independently of the active input method. */
class LiveSuggestionsService : AccessibilityService() {
    private data class Field(val node: Node, val text: String, val bounds: Rect, val available: Rect)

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
        if (!liveSuggestionsPreferences().getBoolean("consent", false)) return null
        val windows = windows
        val keyboard = windows.firstOrNull { it.type == AccessibilityWindowInfo.TYPE_INPUT_METHOD } ?: return null
        val host = windows.firstOrNull { it.isFocused && it.type == AccessibilityWindowInfo.TYPE_APPLICATION }
            ?: return null
        val node = host.root?.findFocus(Node.FOCUS_INPUT) ?: return null
        if (!acceptNode(node) || !node.isFocused || !node.isVisibleToUser || !node.isEditable || node.isPassword ||
            node.packageName == packageName || node.packageName == "com.android.settings" ||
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
        return Field(node, text.toString(), bounds, available)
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
                issue.replacements.isNotEmpty() && issue.matches(text) && dismissalKey(issue) !in dismissed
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
                    dismissed += dismissalKey(issue)
                    issues = issues.drop(1)
                    if (issues.isEmpty()) reviewing = false
                    render(current)
                }
            },
            onApply = { withCurrentField { current -> apply(current, issue) } },
        )
    }

    private fun withCurrentField(action: (Field) -> Unit) {
        val field = focusedField { it == target } ?: return clear()
        if (field.text != checkedText) return clear()
        action(field)
    }

    private fun apply(field: Field, issue: Issue) {
        val replacement = issue.replacements.first()
        if (!issue.matches(field.text)) return clear()
        val updated = field.text.replaceRange(issue.start, issue.end, replacement)
        val selection = field.node.textSelectionEnd
        val caret = when {
            selection < 0 -> updated.length
            selection < issue.start -> selection
            selection <= issue.end -> issue.start + replacement.length
            else -> selection + replacement.length - (issue.end - issue.start)
        }.coerceIn(0, updated.length)
        val applied = field.node.performAction(Node.ACTION_SET_TEXT, Bundle().apply {
            putCharSequence(Node.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, updated)
        })
        if (applied) {
            field.node.performAction(Node.ACTION_SET_SELECTION, Bundle().apply {
                putInt(Node.ACTION_ARGUMENT_SELECTION_START_INT, caret)
                putInt(Node.ACTION_ARGUMENT_SELECTION_END_INT, caret)
            })
            schedule(updated)
        } else {
            clear()
            Toast.makeText(this, "This app did not accept the correction.", Toast.LENGTH_SHORT).show()
        }
    }

    private fun Issue.matches(text: String) =
        start >= 0 && end in start..text.length && end - start == original.length &&
            text.regionMatches(start, original, 0, original.length)

    private fun dismissalKey(issue: Issue) = "${issue.key}:${issue.original}"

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

internal fun supportsWritingSuggestions(inputType: Int): Boolean {
    if (inputType and InputType.TYPE_MASK_CLASS != InputType.TYPE_CLASS_TEXT ||
        inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS != 0
    ) return false
    return when (inputType and InputType.TYPE_MASK_VARIATION) {
        InputType.TYPE_TEXT_VARIATION_NORMAL,
        InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE,
        InputType.TYPE_TEXT_VARIATION_LONG_MESSAGE,
        InputType.TYPE_TEXT_VARIATION_EMAIL_SUBJECT,
        InputType.TYPE_TEXT_VARIATION_WEB_EDIT_TEXT -> true
        else -> false
    }
}

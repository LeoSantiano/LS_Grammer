package app.writiq.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import app.writiq.engine.Category
import app.writiq.engine.Issue
import app.writiq.engine.Writiq
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * The text being written and the engine's suggestions for it. Suggestions follow the text as
 * the writer types (positions shift, touched ones disappear) and are refreshed after a short
 * pause, so underlines never point at the wrong words.
 */
class EditorState(private val scope: CoroutineScope, initial: String = "") {
    var value by mutableStateOf(TextFieldValue(initial))
        private set
    var issues by mutableStateOf<List<Issue>>(emptyList())
        private set
    var activeKey by mutableStateOf<String?>(null)
    var checking by mutableStateOf(false)
        private set
    var checkedOnce by mutableStateOf(false)
        private set
    var lastMicros by mutableLongStateOf(0L)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var layout by mutableStateOf<TextLayoutResult?>(null)

    /** One step back after a bulk change (Fix all, an applied rewrite, shared text). */
    var undo by mutableStateOf<TextFieldValue?>(null)
        private set
    var undoLabel by mutableStateOf("")
        private set

    private var job: Job? = null

    val text: String get() = value.text
    val active: Issue? get() = issues.firstOrNull { it.key == activeKey }

    /** Suggestions that "Fix all" can apply: correctness fixes whose text is still in place. */
    val fixable: List<Issue>
        get() {
            val t = text
            val live = issues
                .filter { it.category == Category.Correctness && it.replacements.isNotEmpty() && it.end <= t.length && t.substring(it.start, it.end) == it.original }
                .sortedBy { it.start }
            val chosen = mutableListOf<Issue>()
            var lastEnd = -1
            for (i in live) if (i.start >= lastEnd) {
                chosen += i
                lastEnd = i.end
            }
            return chosen
        }

    fun onValueChange(new: TextFieldValue) {
        val old = value
        value = new
        if (new.text != old.text) {
            issues = shift(issues, old.text, new.text)
            if (activeKey != null && issues.none { it.key == activeKey }) activeKey = null
            undo = null
            schedule()
        } else if (new.selection != old.selection) {
            // A tap inside an underlined word opens its suggestion.
            val c = new.selection
            activeKey = if (c.collapsed) issues.firstOrNull { c.start in it.start..it.end }?.key else null
        }
    }

    fun schedule(delayMs: Long = 280) {
        job?.cancel()
        job = scope.launch {
            delay(delayMs)
            val snapshot = value.text
            checking = true
            try {
                val result = Writiq.check(snapshot)
                if (value.text == snapshot) {
                    issues = result.issues
                    lastMicros = result.micros
                    error = null
                    checkedOnce = true
                    if (activeKey != null && issues.none { it.key == activeKey }) activeKey = null
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                error = e.message ?: "Checking failed."
            } finally {
                checking = false
            }
        }
    }

    fun select(issue: Issue?) {
        activeKey = issue?.key
    }

    fun next(step: Int) {
        val list = issues.sortedBy { it.start }
        if (list.isEmpty()) return
        val at = list.indexOfFirst { it.key == activeKey }
        val target = when {
            at >= 0 -> list[(at + step + list.size) % list.size]
            step > 0 -> list.firstOrNull { it.start >= value.selection.start } ?: list.first()
            else -> list.lastOrNull { it.end <= value.selection.start } ?: list.last()
        }
        activeKey = target.key
    }

    fun apply(issue: Issue, replacement: String) {
        val t = text
        if (issue.end > t.length || t.substring(issue.start, issue.end) != issue.original) {
            activeKey = null
            schedule(0)
            return
        }
        val newText = t.replaceRange(issue.start, issue.end, replacement)
        val delta = replacement.length - (issue.end - issue.start)
        val following = issues.sortedBy { it.start }.firstOrNull { it.start >= issue.end }
        issues = shift(issues.filter { it.key != issue.key }, t, newText)
        value = TextFieldValue(newText, TextRange(issue.start + replacement.length))
        undo = null
        // Move straight on to the next suggestion, the way a proofreader works down the page.
        activeKey = following?.let { f -> issues.firstOrNull { it.start == f.start + delta && it.id == f.id }?.key }
        schedule(120)
    }

    fun fixAll(): Int {
        val chosen = fixable
        if (chosen.isEmpty()) return 0
        val sb = StringBuilder(text)
        for (i in chosen.asReversed()) sb.replace(i.start, i.end, i.replacements[0])
        keepUndo("Fix all")
        val caret = value.selection.start.coerceAtMost(sb.length)
        value = TextFieldValue(sb.toString(), TextRange(caret))
        issues = emptyList()
        activeKey = null
        schedule(0)
        return chosen.size
    }

    fun ignore(issue: Issue) {
        Writiq.ignore(issue)
        issues = issues.filter { it.id != issue.id }
        activeKey = null
    }

    fun addToDictionary(issue: Issue) {
        Writiq.addWord(issue.original)
        issues = issues.filter { !it.original.equals(issue.original, ignoreCase = true) || it.category != Category.Correctness }
        activeKey = null
        schedule(0)
    }

    /** Replace a range (an applied rewrite), keeping one step of undo. */
    fun replace(start: Int, end: Int, with: String, label: String) {
        val t = text
        if (start < 0 || end > t.length || start > end) return
        keepUndo(label)
        val newText = t.replaceRange(start, end, with)
        value = TextFieldValue(newText, TextRange(start, start + with.length))
        issues = shift(issues, t, newText)
        activeKey = null
        schedule(0)
    }

    /** Replace everything (shared text, a new draft), keeping one step of undo. */
    fun setText(newText: String, label: String?) {
        if (label != null && text.isNotBlank() && text != newText) keepUndo(label) else undo = null
        value = TextFieldValue(newText, TextRange(newText.length))
        issues = emptyList()
        activeKey = null
        schedule(0)
    }

    fun undoLast() {
        val previous = undo ?: return
        undo = null
        value = previous
        issues = emptyList()
        activeKey = null
        schedule(0)
    }

    private fun keepUndo(label: String) {
        undo = value
        undoLabel = label
    }

    companion object {
        /**
         * Keep suggestions aligned with an edit: those before it stay, those after it move, and
         * those it touches are dropped until the next check.
         */
        fun shift(issues: List<Issue>, old: String, new: String): List<Issue> {
            val max = minOf(old.length, new.length)
            var p = 0
            while (p < max && old[p] == new[p]) p++
            var s = 0
            while (s < max - p && old[old.length - 1 - s] == new[new.length - 1 - s]) s++
            val oldEnd = old.length - s
            val delta = new.length - old.length
            return issues.mapNotNull { i ->
                when {
                    i.end < p -> i
                    i.start > oldEnd -> i.copy(start = i.start + delta, end = i.end + delta)
                    else -> null
                }
            }
        }
    }
}

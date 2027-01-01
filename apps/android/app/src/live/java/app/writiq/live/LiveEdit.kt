package app.writiq.live

import android.text.InputType
import android.text.Spanned
import android.text.style.CharacterStyle
import android.text.style.ParagraphStyle
import android.text.style.SuggestionSpan
import app.writiq.engine.Issue

/** The whole field after one correction, with the writer's selection moved to match. */
internal data class LiveEdit(val text: String, val selectionStart: Int, val selectionEnd: Int)

/** Whether the text the engine flagged is still exactly where it was. Offsets are UTF-16, as in Android. */
internal fun Issue.matches(text: String) =
    start >= 0 && end in start..text.length && end - start == original.length &&
        text.regionMatches(start, original, 0, original.length)

/** Applies the first replacement of [issue] to [text], or returns null if the text has moved on. */
internal fun liveEdit(text: String, issue: Issue, selectionStart: Int, selectionEnd: Int): LiveEdit? {
    val replacement = issue.replacements.firstOrNull() ?: return null
    if (!issue.matches(text)) return null
    val updated = text.replaceRange(issue.start, issue.end, replacement)
    fun moved(position: Int) = when {
        position !in 0..text.length -> updated.length
        position <= issue.start -> position
        position < issue.end -> issue.start + replacement.length
        else -> position + replacement.length - (issue.end - issue.start)
    }
    return LiveEdit(updated, moved(selectionStart), moved(selectionEnd))
}

/**
 * Accessibility can only replace a field's whole text, as plain text. That would erase bold, links,
 * mentions and inline images, so Writiq never does it to text that carries any of them.
 */
internal fun hasFormatting(text: CharSequence): Boolean {
    if (text.contains('\uFFFC')) return true
    if (text !is Spanned) return false
    return text.getSpans(0, text.length, Any::class.java).any { span ->
        (span is CharacterStyle || span is ParagraphStyle) && span !is SuggestionSpan &&
            // The keyboard's own underline and highlight of the word being composed.
            text.getSpanFlags(span) and Spanned.SPAN_COMPOSING == 0
    }
}

/** What a field holds after Writiq asked its app to replace [before] with [requested]. */
internal enum class ApplyResult { Applied, Waiting, Changed }

internal fun applyResult(before: String, requested: String, now: String) = when (now) {
    requested -> ApplyResult.Applied
    before -> ApplyResult.Waiting
    else -> ApplyResult.Changed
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

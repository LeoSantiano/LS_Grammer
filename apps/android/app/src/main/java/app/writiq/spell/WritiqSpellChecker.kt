package app.writiq.spell

import android.os.Build
import android.service.textservice.SpellCheckerService
import android.view.textservice.SentenceSuggestionsInfo
import android.view.textservice.SuggestionsInfo
import android.view.textservice.TextInfo
import app.writiq.engine.Category
import app.writiq.engine.Issue
import app.writiq.engine.Writiq

/**
 * Android's system spell checker, backed by the Writiq engine on this device. Apps that use the
 * platform text services (for example many note and messaging apps with the default text
 * fields) underline what it reports. Only correctness issues are reported here: style advice
 * belongs in Writiq itself, not as red lines in someone else's app.
 */
class WritiqSpellChecker : SpellCheckerService() {
    override fun onCreate() {
        super.onCreate()
        Writiq.init(this)
    }

    override fun createSession(): Session = WritiqSession()

    private class WritiqSession : Session() {
        private var english = true

        override fun onCreate() {
            val tag = locale.orEmpty()
            english = tag.isEmpty() || tag.startsWith("en")
        }

        override fun onGetSuggestions(textInfo: TextInfo, suggestionsLimit: Int): SuggestionsInfo {
            val word = textInfo.text.orEmpty()
            val info = if (!english || word.isBlank()) {
                SuggestionsInfo(SuggestionsInfo.RESULT_ATTR_IN_THE_DICTIONARY, emptyArray())
            } else {
                val issue = check(word).firstOrNull { (it.kind == "spelling" || it.kind == "typo") && it.start == 0 && it.end == word.length }
                if (issue == null) {
                    SuggestionsInfo(SuggestionsInfo.RESULT_ATTR_IN_THE_DICTIONARY, emptyArray())
                } else {
                    suggestionsFor(issue, suggestionsLimit, typo = true)
                }
            }
            info.setCookieAndSequence(textInfo.cookie, textInfo.sequence)
            return info
        }

        override fun onGetSentenceSuggestionsMultiple(textInfos: Array<TextInfo>, suggestionsLimit: Int): Array<SentenceSuggestionsInfo> =
            textInfos.map { sentence(it, suggestionsLimit) }.toTypedArray()

        private fun sentence(textInfo: TextInfo, limit: Int): SentenceSuggestionsInfo {
            val text = textInfo.text.orEmpty()
            val issues = if (!english || text.isBlank()) emptyList() else check(text)
            val grammarSupported = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
            val reported = issues.filter { i ->
                i.end <= text.length && i.start < i.end && (isTypo(i) || grammarSupported)
            }
            val infos = reported.map { i ->
                suggestionsFor(i, limit, typo = isTypo(i)).also { it.setCookieAndSequence(textInfo.cookie, textInfo.sequence) }
            }
            return SentenceSuggestionsInfo(
                infos.toTypedArray(),
                reported.map { it.start }.toIntArray(),
                reported.map { it.end - it.start }.toIntArray(),
            )
        }

        private fun isTypo(i: Issue) = i.kind == "spelling" || i.kind == "typo"

        private fun check(text: String): List<Issue> = try {
            Writiq.checkNow(text).issues.filter { it.category == Category.Correctness }
        } catch (_: Exception) {
            emptyList()
        }

        private fun suggestionsFor(issue: Issue, limit: Int, typo: Boolean): SuggestionsInfo {
            val suggestions = issue.replacements.filter { it.isNotBlank() }.take(limit.coerceAtLeast(1)).toTypedArray()
            var attrs = if (typo || Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
                SuggestionsInfo.RESULT_ATTR_LOOKS_LIKE_TYPO
            } else {
                SuggestionsInfo.RESULT_ATTR_LOOKS_LIKE_GRAMMAR_ERROR
            }
            if (suggestions.isNotEmpty()) attrs = attrs or SuggestionsInfo.RESULT_ATTR_HAS_RECOMMENDED_SUGGESTIONS
            return SuggestionsInfo(attrs, suggestions)
        }
    }
}

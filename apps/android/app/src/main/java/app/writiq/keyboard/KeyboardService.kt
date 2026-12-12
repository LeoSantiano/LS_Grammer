package app.writiq.keyboard

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.inputmethodservice.InputMethodService
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.ExtractedTextRequest
import app.writiq.engine.Category
import app.writiq.engine.Issue
import app.writiq.engine.Writiq
import app.writiq.ui.MainActivity
import org.json.JSONObject
import java.util.concurrent.Executors

/**
 * The Writiq keyboard (an Android input method).
 *
 * As you type: word completions in the strip, spelling corrections from the Writiq engine (the
 * centre slot, applied by space when the fix is unambiguous; Delete right after undoes it), and a
 * grammar fix for the sentence you just finished. The toolbar fixes every mistake in the field.
 *
 * Privacy: everything runs on this device; the keyboard has no network access of its own. In
 * password, email, web-address and PIN fields it shows plain keys only: no suggestions, no
 * checking, no learning and no clipboard chip. Fields that ask for no personalised learning
 * (incognito tabs, for example) are never learned from. Learned words stay in this app's private
 * storage and can be cleared in Settings.
 */
class KeyboardService : InputMethodService(), KeyboardHost {
    private lateinit var suggest: Suggest
    private var view: KeyboardView? = null
    private val main = Handler(Looper.getMainLooper())
    private val engine = Executors.newSingleThreadExecutor()
    private val prefs by lazy { getSharedPreferences(PREFS, Context.MODE_PRIVATE) }

    // Field state
    private var sensitive = false
    private var noSuggest = false
    private var noLearn = false
    private var multiLine = false
    private var enterAction = EditorInfo.IME_ACTION_NONE
    private var selStart = 0
    private var selEnd = 0

    // Typing state
    private val word = StringBuilder()
    private val corrections = HashMap<String, String?>() // word -> best spelling fix, null = correct
    private var lastAuto: Pair<String, String>? = null // (typed, applied) right before the caret
    private val rejected = HashSet<String>() // words the writer undid an autocorrect for
    private var sentenceFix: SentenceFix? = null
    private var slots: List<Slot> = emptyList()
    private var status: String? = null
    private var checkSeq = 0

    private data class SentenceFix(val issue: Issue, val base: Int, val replacement: String)

    override fun onCreate() {
        super.onCreate()
        Writiq.init(this)
        val common = assets.open("keyboard/words.txt").bufferedReader().readLines().filter { it.isNotBlank() && !it.startsWith("#") }
        suggest = Suggest(common)
        suggest.setLearned(loadLearned())
        engine.execute { runCatching { Writiq.checkNow("Writiq warms up its rules here.") } }
    }

    override fun onDestroy() {
        saveLearned()
        engine.shutdownNow()
        super.onDestroy()
    }

    override fun onCreateInputView(): View = KeyboardView(this, this).also { view = it }

    override fun onStartInput(info: EditorInfo, restarting: Boolean) {
        super.onStartInput(info, restarting)
        val cls = info.inputType and InputType.TYPE_MASK_CLASS
        val variation = info.inputType and InputType.TYPE_MASK_VARIATION
        sensitive = (cls == InputType.TYPE_CLASS_TEXT && variation in SENSITIVE_TEXT) ||
            (cls == InputType.TYPE_CLASS_NUMBER && variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD)
        noSuggest = sensitive || cls != InputType.TYPE_CLASS_TEXT || (info.inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS) != 0
        noLearn = noSuggest || (info.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0 || !prefs.getBoolean(KEY_LEARN, true)
        multiLine = (info.inputType and InputType.TYPE_TEXT_FLAG_MULTI_LINE) != 0
        enterAction = if ((info.imeOptions and EditorInfo.IME_FLAG_NO_ENTER_ACTION) != 0) EditorInfo.IME_ACTION_NONE else info.imeOptions and EditorInfo.IME_MASK_ACTION
        selStart = info.initialSelStart
        selEnd = info.initialSelEnd
        word.clear()
        lastAuto = null
        sentenceFix = null
        status = null
        suggest.setPersonal(Writiq.settings.value.personalWords)
    }

    override fun onStartInputView(info: EditorInfo, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        val cls = info.inputType and InputType.TYPE_MASK_CLASS
        val variation = info.inputType and InputType.TYPE_MASK_VARIATION
        val numeric = cls == InputType.TYPE_CLASS_NUMBER || cls == InputType.TYPE_CLASS_PHONE || cls == InputType.TYPE_CLASS_DATETIME
        val email = variation == InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS || variation == InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS
        view?.configure(if (numeric) Layer.Numbers else Layer.Letters, email, enterLabel())
        updateShift()
        refresh()
    }

    override fun onFinishInput() {
        super.onFinishInput()
        word.clear()
        saveLearned()
    }

    override fun onUpdateSelection(oldSelStart: Int, oldSelEnd: Int, newSelStart: Int, newSelEnd: Int, candidatesStart: Int, candidatesEnd: Int) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
        selStart = newSelStart
        selEnd = newSelEnd
        // The writer moved the caret away from the word being typed: keep the word as it is.
        if (word.isNotEmpty() && (newSelStart != newSelEnd || newSelEnd != candidatesEnd)) {
            currentInputConnection?.finishComposingText()
            word.clear()
            lastAuto = null
            refresh()
        }
    }

    // ---- keys -----------------------------------------------------------------------------------
    override fun onText(text: String) {
        val ic = currentInputConnection ?: return
        val c = text.singleOrNull()
        if (c != null && (c.isLetter() || (c == '\'' && word.isNotEmpty())) && view?.layer != Layer.Numbers) {
            word.append(c)
            lastAuto = null
            ic.setComposingText(word, 1)
            if (view?.shift == Shift.Once) view?.setShift(Shift.Off)
            lookUp(word.toString())
            refresh()
            return
        }
        // Punctuation and symbols end the word first.
        commitWord(autocorrect = c != null && c in ".,!?;:")
        ic.commitText(text, 1)
        if (c != null && c in ".!?") scheduleSentenceCheck()
        updateShift()
        refresh()
    }

    override fun onSpace() {
        val ic = currentInputConnection ?: return
        if (word.isEmpty()) {
            // Double space after a word: full stop, as most keyboards do.
            val before = ic.getTextBeforeCursor(2, 0)?.toString().orEmpty()
            if (before.length == 2 && before[1] == ' ' && before[0].isLetterOrDigit() && !noSuggest) {
                ic.deleteSurroundingText(1, 0)
                ic.commitText(". ", 1)
                updateShift()
                refresh()
                return
            }
        }
        commitWord(autocorrect = true)
        ic.commitText(" ", 1)
        scheduleSentenceCheck()
        updateShift()
        refresh()
    }

    override fun onBackspace() {
        val ic = currentInputConnection ?: return
        if (word.isNotEmpty()) {
            word.setLength(word.length - 1)
            if (word.isEmpty()) ic.commitText("", 1) else ic.setComposingText(word, 1)
            lookUp(word.toString())
            refresh()
            return
        }
        val undo = lastAuto
        if (undo != null) {
            // Delete straight after an autocorrect puts back what the writer typed.
            val (typed, applied) = undo
            val before = ic.getTextBeforeCursor(applied.length + 1, 0)?.toString()
            if (before == "$applied ") {
                ic.deleteSurroundingText(applied.length + 1, 0)
                ic.commitText(typed, 1)
                rejected.add(typed.lowercase())
                if (!noLearn) suggest.learn(typed)
                lastAuto = null
                refresh()
                return
            }
            lastAuto = null
        }
        if (selStart != selEnd) ic.commitText("", 1) else sendDownUpKeyEvents(KeyEvent.KEYCODE_DEL)
        sentenceFix = null
        updateShift()
        refresh()
    }

    override fun onEnter() {
        val ic = currentInputConnection ?: return
        commitWord(autocorrect = true)
        if (enterAction != EditorInfo.IME_ACTION_NONE && enterAction != EditorInfo.IME_ACTION_UNSPECIFIED && !multiLine) {
            ic.performEditorAction(enterAction)
        } else {
            ic.commitText("\n", 1)
        }
        updateShift()
        refresh()
    }

    override fun onShift() {
        val v = view ?: return
        v.setShift(
            when (v.shift) {
                Shift.Off -> Shift.Once
                Shift.Once -> Shift.Locked
                Shift.Locked -> Shift.Off
            },
        )
    }

    override fun haptics(): Boolean = prefs.getBoolean(KEY_HAPTICS, true)

    // ---- suggestions ----------------------------------------------------------------------------
    override fun onSuggestion(index: Int) {
        val ic = currentInputConnection ?: return
        val slot = slots.getOrNull(index) ?: return
        when (slot.kind) {
            Slot.Kind.Fix -> applySentenceFix()
            Slot.Kind.Clip -> clipText()?.let { ic.commitText(it, 1) }
            Slot.Kind.Status -> {}
            Slot.Kind.Literal -> {
                // Keep exactly what was typed, and stop correcting it.
                val typed = word.toString()
                rejected.add(typed.lowercase())
                if (!noLearn) suggest.learn(typed)
                ic.commitText("$typed ", 1)
                word.clear()
            }
            else -> {
                if (word.isNotEmpty()) {
                    val chosen = slot.text
                    ic.commitText("$chosen ", 1)
                    if (!noLearn && slot.kind != Slot.Kind.Correction) suggest.learn(chosen)
                    word.clear()
                }
            }
        }
        lastAuto = null
        scheduleSentenceCheck()
        updateShift()
        refresh()
    }

    /** Finish the word being typed, correcting it first if that's safe. */
    private fun commitWord(autocorrect: Boolean) {
        val ic = currentInputConnection ?: return
        if (word.isEmpty()) return
        val typed = word.toString()
        val fix = corrections[typed]
        if (autocorrect && fix != null && !noSuggest && prefs.getBoolean(KEY_AUTOCORRECT, true) &&
            typed.lowercase() !in rejected && !suggest.isKnown(typed) && Suggest.confidentFix(typed, fix)
        ) {
            val applied = Suggest.matchCase(typed, fix)
            ic.commitText(applied, 1)
            lastAuto = typed to applied
        } else {
            ic.finishComposingText()
            if (!noLearn && corrections[typed] == null && corrections.containsKey(typed)) suggest.learn(typed)
        }
        word.clear()
    }

    /** Ask the engine whether the word being typed is misspelled (off the main thread). */
    private fun lookUp(w: String) {
        if (noSuggest || w.length < 2 || corrections.containsKey(w)) return
        engine.execute {
            val fix = runCatching {
                Writiq.checkNow(w).issues.firstOrNull { (it.kind == "spelling" || it.kind == "typo") && it.start == 0 && it.end == w.length }
                    ?.replacements?.firstOrNull { it.isNotBlank() }
            }.getOrNull()
            main.post {
                corrections[w] = fix
                if (corrections.size > 500) corrections.keys.take(200).toList().forEach { corrections.remove(it) }
                if (word.toString() == w) refresh()
            }
        }
    }

    /** After a sentence or word ends, look for a grammar fix in the sentence just written. */
    private fun scheduleSentenceCheck() {
        sentenceFix = null
        if (noSuggest) return
        val ic = currentInputConnection ?: return
        val text = ic.getTextBeforeCursor(400, 0)?.toString() ?: return
        val base = selStart - text.length
        val seq = ++checkSeq
        engine.execute {
            val found = runCatching {
                val issues = Writiq.checkNow(text).issues
                val sentenceStart = maxOf(text.lastIndexOfAny(charArrayOf('.', '!', '?', '\n'), (text.length - 2).coerceAtLeast(0)) + 1, 0)
                issues.lastOrNull { i ->
                    i.category == Category.Correctness && i.kind != "spelling" && i.kind != "typo" &&
                        i.end >= sentenceStart && i.replacements.isNotEmpty() && i.original.isNotBlank()
                }
            }.getOrNull()
            main.post {
                if (seq != checkSeq || found == null || word.isNotEmpty()) return@post
                sentenceFix = SentenceFix(found, base, found.replacements.first())
                refresh()
            }
        }
    }

    private fun applySentenceFix() {
        val f = sentenceFix ?: return
        val ic = currentInputConnection ?: return
        val start = f.base + f.issue.start
        val end = f.base + f.issue.end
        val current = ic.getTextBeforeCursor(selStart - start, 0)?.toString() ?: return
        if (!current.startsWith(f.issue.original)) return // the text changed since the check
        val newCaret = selStart + f.replacement.length - (end - start)
        ic.beginBatchEdit()
        ic.setComposingRegion(start, end)
        ic.setComposingText(f.replacement, 1)
        ic.finishComposingText()
        ic.setSelection(newCaret, newCaret)
        ic.endBatchEdit()
        sentenceFix = null
    }

    // ---- toolbar --------------------------------------------------------------------------------
    override fun onToolbar(action: ToolbarAction) {
        when (action) {
            ToolbarAction.FixAll -> fixAll()
            ToolbarAction.Emoji -> view?.setLayer(Layer.Emoji)
            ToolbarAction.Paste -> clipText()?.let {
                commitWord(autocorrect = false)
                currentInputConnection?.commitText(it, 1)
            }
            ToolbarAction.Settings -> startActivity(
                Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra(MainActivity.OPEN_SETTINGS, true),
            )
        }
        refresh()
    }

    /** Fix every mistake (spelling, grammar, punctuation) in the field, as one undoable batch. */
    private fun fixAll() {
        if (noSuggest) {
            flash("Writiq doesn’t check this kind of field.")
            return
        }
        commitWord(autocorrect = false)
        val ic = currentInputConnection ?: return
        val et = ic.getExtractedText(ExtractedTextRequest().apply { hintMaxChars = 20_000 }, 0)
        val text = et?.text?.toString()
        if (et == null || text.isNullOrBlank()) {
            flash("Nothing to check yet.")
            return
        }
        val offset = et.startOffset
        flash("Checking…")
        engine.execute {
            val issues = runCatching { Writiq.checkNow(text).issues }.getOrDefault(emptyList())
                .filter { it.category == Category.Correctness && it.replacements.isNotEmpty() && it.end <= text.length }
            main.post {
                val ic2 = currentInputConnection ?: return@post
                val now = ic2.getExtractedText(ExtractedTextRequest().apply { hintMaxChars = 20_000 }, 0)?.text?.toString()
                if (now != text) {
                    flash("The text changed. Try again.")
                    return@post
                }
                var applied = 0
                var shift = 0
                var lastEnd = Int.MAX_VALUE
                ic2.beginBatchEdit()
                for (i in issues.sortedByDescending { it.start }) {
                    if (i.end > lastEnd) continue // overlapping suggestion
                    val rep = i.replacements.first()
                    ic2.setComposingRegion(offset + i.start, offset + i.end)
                    ic2.setComposingText(rep, 1)
                    ic2.finishComposingText()
                    if (offset + i.end <= selStart) shift += rep.length - (i.end - i.start)
                    lastEnd = i.start
                    applied++
                }
                val caret = selStart + shift
                ic2.setSelection(caret, caret)
                ic2.endBatchEdit()
                flash(if (applied == 0) "No mistakes found." else "Fixed $applied mistake${if (applied == 1) "" else "s"}.")
            }
        }
    }

    private fun clipText(): String? {
        if (sensitive) return null
        val cm = getSystemService(ClipboardManager::class.java) ?: return null
        val clip = runCatching { cm.primaryClip }.getOrNull() ?: return null
        if (clip.itemCount == 0) return null
        return clip.getItemAt(0).coerceToText(this)?.toString()?.takeIf { it.isNotBlank() }
    }

    private fun flash(message: String) {
        status = message
        refresh()
        main.postDelayed({
            if (status == message) {
                status = null
                refresh()
            }
        }, 2500)
    }

    // ---- strip ----------------------------------------------------------------------------------
    private fun refresh() {
        val v = view ?: return
        val w = word.toString()
        val list = mutableListOf<Slot>()
        val s = status
        when {
            s != null -> list += Slot(s, Slot.Kind.Status)
            noSuggest -> list += Slot(if (sensitive) "Private field: suggestions are off" else "", Slot.Kind.Status)
            w.isNotEmpty() -> {
                val fix = corrections[w]?.let { Suggest.matchCase(w, it) }
                val completions = suggest.complete(w, 3).filter { it != fix && !it.equals(w, ignoreCase = true) }
                list += Slot(w, Slot.Kind.Literal)
                if (fix != null && w.lowercase() !in rejected) {
                    list += Slot(fix, Slot.Kind.Correction)
                    completions.firstOrNull()?.let { list += Slot(it, Slot.Kind.Plain) }
                } else {
                    completions.getOrNull(0)?.let { list += Slot(it, Slot.Kind.Best) }
                    completions.getOrNull(1)?.let { list += Slot(it, Slot.Kind.Plain) }
                }
            }
            sentenceFix != null -> {
                val f = sentenceFix!!
                list += Slot("${f.issue.original} → ${f.replacement}", Slot.Kind.Fix)
            }
            else -> {
                val clip = clipText()
                if (clip != null) list += Slot("Paste “${clip.take(24).replace('\n', ' ')}${if (clip.length > 24) "…" else ""}”", Slot.Kind.Clip)
                else list += Slot("Checked on this device", Slot.Kind.Status)
            }
        }
        slots = list
        v.showSlots(list)
    }

    private fun updateShift() {
        val v = view ?: return
        if (v.shift == Shift.Locked || v.layer != Layer.Letters) return
        val ic = currentInputConnection ?: return
        val info = currentInputEditorInfo ?: return
        val caps = info.inputType != InputType.TYPE_NULL && ic.getCursorCapsMode(info.inputType) != 0
        v.setShift(if (caps) Shift.Once else Shift.Off)
    }

    private fun enterLabel(): String = when {
        multiLine -> "⏎"
        enterAction == EditorInfo.IME_ACTION_GO -> "Go"
        enterAction == EditorInfo.IME_ACTION_SEARCH -> "Search"
        enterAction == EditorInfo.IME_ACTION_SEND -> "Send"
        enterAction == EditorInfo.IME_ACTION_NEXT -> "Next"
        enterAction == EditorInfo.IME_ACTION_DONE -> "Done"
        enterAction == EditorInfo.IME_ACTION_PREVIOUS -> "Back"
        else -> "⏎"
    }

    // ---- learned words (private app storage only) ----------------------------------------------
    private fun loadLearned(): Map<String, Int> = runCatching {
        val o = JSONObject(prefs.getString(KEY_LEARNED, "{}") ?: "{}")
        o.keys().asSequence().associateWith { o.getInt(it) }
    }.getOrDefault(emptyMap())

    private fun saveLearned() {
        if (!::suggest.isInitialized) return
        prefs.edit().putString(KEY_LEARNED, JSONObject(suggest.learnedSnapshot() as Map<*, *>).toString()).apply()
    }

    companion object {
        const val PREFS = "writiq_keyboard"
        const val KEY_AUTOCORRECT = "autocorrect"
        const val KEY_HAPTICS = "haptics"
        const val KEY_LEARN = "learn"
        const val KEY_LEARNED = "learned"

        private val SENSITIVE_TEXT = setOf(
            InputType.TYPE_TEXT_VARIATION_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_URI,
        )

        /** Forget every learned word (Settings → Writiq keyboard). */
        fun clearLearned(context: Context) {
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().remove(KEY_LEARNED).apply()
        }
    }
}

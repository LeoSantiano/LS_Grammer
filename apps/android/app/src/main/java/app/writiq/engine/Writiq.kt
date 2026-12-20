package app.writiq.engine

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/** Writer preferences, kept on this device only. */
data class Settings(
    val variety: String = "en-US",
    val audience: String = "local",
    val strictness: String = "balanced",
    val personalWords: Set<String> = emptySet(),
    val disabledRules: Set<String> = emptySet(),
    val ignored: Set<String> = emptySet(),
    val model: String? = null,
    val advancedAi: Boolean = true,
    val defaultAiSetupDone: Boolean = false,
    val onboarded: Boolean = false,
)

data class Rewrite(val original: String, val output: String, val facts: FactReport, val replaces: Boolean)

/**
 * One engine per process, shared by the app, "Fix with Writiq" and the system spell checker.
 * All calls are thread-safe; the Rust side serialises access.
 */
object Writiq {
    private lateinit var appContext: Context
    private val lock = Any()
    private var engine = 0L
    private var ai = 0L
    private val _settings = MutableStateFlow(Settings())
    val settings: StateFlow<Settings> = _settings

    val VARIETIES = listOf(
        "en-US" to "American English",
        "en-GB" to "British English",
        "en-IN" to "Indian English",
        "en-CA" to "Canadian English",
        "en-AU" to "Australian English",
    )

    fun init(context: Context) {
        synchronized(lock) {
            if (::appContext.isInitialized) return
            appContext = context.applicationContext
            _settings.value = load()
        }
    }

    private fun prefs() = appContext.getSharedPreferences("writiq", Context.MODE_PRIVATE)

    private fun load(): Settings {
        val raw = prefs().getString("settings", null) ?: return Settings()
        return try {
            val o = JSONObject(raw)
            fun set(name: String): Set<String> {
                val a = o.optJSONArray(name) ?: return emptySet()
                return (0 until a.length()).map { a.getString(it) }.toSet()
            }
            Settings(
                variety = o.optString("variety", "en-US"),
                audience = o.optString("audience", "local"),
                strictness = o.optString("strictness", "balanced"),
                personalWords = set("personalWords"),
                disabledRules = set("disabledRules"),
                ignored = set("ignored"),
                model = if (o.isNull("model")) null else o.optString("model").ifEmpty { null },
                advancedAi = o.optBoolean("advancedAi", true),
                defaultAiSetupDone = o.optBoolean("defaultAiSetupDone"),
                onboarded = o.optBoolean("onboarded"),
            )
        } catch (_: Exception) {
            Settings()
        }
    }

    private fun save(s: Settings) {
        val o = JSONObject()
            .put("variety", s.variety)
            .put("audience", s.audience)
            .put("strictness", s.strictness)
            .put("personalWords", JSONArray(s.personalWords.toList()))
            .put("disabledRules", JSONArray(s.disabledRules.toList()))
            .put("ignored", JSONArray(s.ignored.toList()))
            .put("model", s.model ?: JSONObject.NULL)
            .put("advancedAi", s.advancedAi)
            .put("defaultAiSetupDone", s.defaultAiSetupDone)
            .put("onboarded", s.onboarded)
        prefs().edit().putString("settings", o.toString()).apply()
    }

    private fun configJson(s: Settings): String = JSONObject()
        .put("variety", s.variety)
        .put("audience", s.audience)
        .put("strictness", s.strictness)
        .put("personalWords", JSONArray(s.personalWords.sorted()))
        .put("disabledRules", JSONArray(s.disabledRules.toList()))
        .toString()

    private fun engineHandle(): Long = synchronized(lock) {
        if (engine == 0L) engine = Native.engineNew(configJson(_settings.value))
        engine
    }

    fun update(transform: (Settings) -> Settings) {
        val before = _settings.value
        val after = transform(before)
        _settings.value = after
        save(after)
        val engineChanged = configJson(before) != configJson(after)
        if (engineChanged) synchronized(lock) {
            if (engine != 0L) Native.engineSetConfig(engine, configJson(after))
        }
    }

    /** Check text. Blocking; use [check] from coroutines. */
    fun checkNow(text: String): CheckResult {
        val result = Parse.check(Native.engineCheck(engineHandle(), text))
        val ignored = _settings.value.ignored
        return if (ignored.isEmpty()) result else result.copy(issues = result.issues.filter { it.id !in ignored })
    }

    suspend fun check(text: String): CheckResult = withContext(Dispatchers.Default) { checkNow(text) }

    /** Start the engine early so the first check is quick. */
    suspend fun warmUp() = withContext(Dispatchers.Default) { checkNow("Writiq warms up its rules here.") }

    fun version(): String = Native.version()

    suspend fun diff(old: String, new: String): List<Segment> =
        withContext(Dispatchers.Default) { DiffParse.segments(Native.diffWords(old, new)) }

    fun ignore(issue: Issue) = update { it.copy(ignored = it.ignored + issue.id) }

    fun addWord(word: String) = update { it.copy(personalWords = it.personalWords + word.trim()) }

    // ---- the draft in the app, kept between launches ---------------------------------------

    fun loadDraft(): String? = prefs().getString("draft", null)

    fun saveDraft(text: String) = prefs().edit().putString("draft", text).apply()

    // ---- local AI -------------------------------------------------------------------------

    private fun aiHandle(): Long = synchronized(lock) {
        if (ai == 0L) ai = Native.aiNew(File(appContext.filesDir, "models").path)
        ai
    }

    suspend fun aiStatus(): AiStatus = withContext(Dispatchers.IO) { Parse.ai(Native.aiStatus(aiHandle())) }

    suspend fun download(id: String, onProgress: (received: Long, total: Long, stage: String) -> Unit) =
        withContext(Dispatchers.IO) {
            Native.aiDownload(aiHandle(), id) { r, t, s -> onProgress(r, t, s) }
        }

    fun cancelDownload(id: String) = Native.aiCancelDownload(aiHandle(), id)

    suspend fun removeModel(id: String) = withContext(Dispatchers.IO) {
        Native.aiRemove(aiHandle(), id)
        if (_settings.value.model == id) update { it.copy(model = null) }
    }

    fun stopGeneration() = Native.aiStop(aiHandle())

    /** Free the model's memory, for example when the app leaves the screen. */
    fun unloadModel() {
        if (ai != 0L) Native.aiUnload(ai)
    }

    private val chunkedTasks = setOf("fix", "improve", "paraphrase", "tone", "simplify", "translate", "toEnglish")

    /**
     * Run a rewriting task on the chosen model: prompt, generate, clean up, then compare the
     * result with the original so changed facts are pointed out before the writer accepts it.
     */
    suspend fun rewrite(task: JSONObject, text: String, model: ModelInfo, onPartial: (String) -> Unit): Rewrite =
        withContext(Dispatchers.Default) {
            val type = task.getString("type")
            val variety = _settings.value.variety
            val pieces = if (type in chunkedTasks) {
                val a = JSONArray(Native.chunks(text, 1200))
                (0 until a.length()).map { a.getJSONObject(it) }.map { Triple(it.getInt("start"), it.getInt("end"), it.getBoolean("has_text")) }
            } else {
                listOf(Triple(0, text.length, true))
            }
            val stops = if (model.chatFormat == "gemma") JSONArray(listOf("<end_of_turn>")) else JSONArray(listOf("<|im_end|>", "<|im_start|>", "<|endoftext|>"))
            val out = StringBuilder()
            var factMode = "strict"
            for ((start, end, hasText) in pieces) {
                ensureActive()
                val part = text.substring(start, end)
                if (!hasText) {
                    out.append(part)
                    continue
                }
                val promptJson = Native.buildPrompt(task.toString(), part, variety)
                val prompt = JSONObject(promptJson)
                factMode = prompt.optString("factMode", "strict")
                val rendered = Native.renderPrompt(model.chatFormat, promptJson)
                val params = JSONObject()
                    .put("temperature", prompt.getDouble("temperature"))
                    .put("topP", prompt.getDouble("topP"))
                    .put("topK", prompt.getInt("topK"))
                    .put("repeatPenalty", prompt.getDouble("repeatPenalty"))
                    .put("maxTokens", prompt.getInt("maxTokens"))
                    .put("stop", stops)
                val streamed = StringBuilder()
                val raw = Native.aiGenerate(aiHandle(), model.id, rendered, params.toString()) { piece ->
                    streamed.append(piece)
                    onPartial(out.toString() + streamed)
                }
                out.append(Native.cleanOutput(task.toString(), part, raw))
                onPartial(out.toString())
            }
            ensureActive()
            val output = out.toString()
            Rewrite(text, output, Parse.facts(Native.factCheck(text, output, factMode)), type !in setOf("explain", "summarize"))
        }
}

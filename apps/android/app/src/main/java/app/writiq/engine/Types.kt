package app.writiq.engine

import org.json.JSONArray
import org.json.JSONObject

enum class Category(val key: String, val label: String) {
    Correctness("correctness", "Correctness"),
    Clarity("clarity", "Clarity"),
    Style("style", "Style"),
    Audience("audience", "Audience");

    companion object {
        fun of(key: String) = entries.firstOrNull { it.key == key } ?: Correctness
    }
}

data class Issue(
    val id: String,
    val start: Int,
    val end: Int,
    val category: Category,
    val kind: String,
    val rule: String,
    val title: String,
    val message: String,
    val explanation: String?,
    val original: String,
    val replacements: List<String>,
) {
    /** A stable key for lists: the same mistake can appear more than once. */
    val key: String get() = "$id-$start"
}

data class CheckResult(val issues: List<Issue>, val foreignSpans: Int, val varietyHint: String?, val micros: Long)

data class FactItem(val kind: String, val text: String)

data class FactReport(val missing: List<FactItem>, val added: List<FactItem>, val negationChanged: Boolean, val ok: Boolean)

data class ModelInfo(
    val id: String,
    val name: String,
    val summary: String,
    val parameters: String,
    val sizeBytes: Long,
    val minRamGb: Int,
    val license: String,
    val licenseUrl: String,
    val chatFormat: String,
    val recommended: Boolean,
    val installed: Boolean,
)

data class AiStatus(val supported: Boolean, val reason: String?, val models: List<ModelInfo>, val ramGb: Double?)

private fun JSONArray.strings(): List<String> = (0 until length()).map { getString(it) }

private fun JSONObject.optStringOrNull(name: String): String? = if (isNull(name) || !has(name)) null else getString(name)

object Parse {
    fun check(json: String): CheckResult {
        val o = JSONObject(json)
        val arr = o.getJSONArray("issues")
        val issues = (0 until arr.length()).map { k ->
            val i = arr.getJSONObject(k)
            Issue(
                id = i.getString("id"),
                start = i.getInt("start"),
                end = i.getInt("end"),
                category = Category.of(i.getString("category")),
                kind = i.getString("kind"),
                rule = i.getString("rule"),
                title = i.getString("title"),
                message = i.getString("message"),
                explanation = i.optStringOrNull("explanation"),
                original = i.getString("original"),
                replacements = i.getJSONArray("replacements").strings(),
            )
        }
        return CheckResult(
            issues = issues,
            foreignSpans = o.optJSONArray("foreignSpans")?.length() ?: 0,
            varietyHint = o.optStringOrNull("varietyHint"),
            micros = o.optLong("elapsedMicros", 0),
        )
    }

    fun facts(json: String): FactReport {
        val o = JSONObject(json)
        fun items(name: String): List<FactItem> {
            val a = o.optJSONArray(name) ?: return emptyList()
            return (0 until a.length()).map { FactItem(a.getJSONObject(it).getString("kind"), a.getJSONObject(it).getString("text")) }
        }
        return FactReport(items("missing"), items("added"), o.optBoolean("negationChanged"), o.optBoolean("ok", true))
    }

    fun ai(json: String): AiStatus {
        val o = JSONObject(json)
        val arr = o.getJSONArray("models")
        val models = (0 until arr.length()).map { k ->
            val m = arr.getJSONObject(k)
            ModelInfo(
                id = m.getString("id"),
                name = m.getString("name"),
                summary = m.getString("summary"),
                parameters = m.getString("parameters"),
                sizeBytes = m.getLong("sizeBytes"),
                minRamGb = m.getInt("minRamGb"),
                license = m.getString("license"),
                licenseUrl = m.getString("licenseUrl"),
                chatFormat = m.getString("chatFormat"),
                recommended = m.optBoolean("recommended"),
                installed = m.optBoolean("installed"),
            )
        }
        return AiStatus(o.getBoolean("supported"), o.optStringOrNull("reason"), models, if (o.isNull("ramGb")) null else o.getDouble("ramGb"))
    }
}

/** A piece of a word-level diff: unchanged text, or a change from [old] to [new]. */
data class Segment(val changed: Boolean, val text: String, val old: String, val new: String)

object DiffParse {
    fun segments(json: String): List<Segment> {
        val a = JSONArray(json)
        return (0 until a.length()).map { k ->
            val s = a.getJSONObject(k)
            if (s.getString("kind") == "same") Segment(false, s.getString("text"), "", "")
            else Segment(true, "", s.optString("old"), s.optString("new"))
        }
    }
}

package app.writiq.keyboard

/**
 * Word suggestions for the Writiq keyboard, entirely on the device.
 *
 * Completions come from the writer's own words (personal dictionary and, if they allow it, words
 * the keyboard learned from what they typed) and a built-in list of common written English.
 * Corrections come from the Writiq engine (see [KeyboardService]); this class only ranks words.
 * Pure Kotlin, so it is unit-tested on the JVM.
 */
class Suggest(common: List<String>) {
    private val rank = HashMap<String, Int>().apply { common.forEachIndexed { i, w -> putIfAbsent(w.lowercase(), i) } }
    private val size = rank.size.coerceAtLeast(1)
    private val learned = HashMap<String, Int>()
    private val personal = HashMap<String, String>() // lowercase -> as written ("Writiq")

    fun setPersonal(words: Collection<String>) {
        personal.clear()
        words.forEach { personal[it.lowercase()] = it }
    }

    fun setLearned(counts: Map<String, Int>) {
        learned.clear()
        learned.putAll(counts)
    }

    fun learnedSnapshot(): Map<String, Int> = HashMap(learned)

    /** Remember a word the writer typed and kept. Callers check privacy rules first. */
    fun learn(word: String) {
        val w = word.lowercase()
        if (w.length < 3 || !w.all { it.isLetter() || it == '\'' }) return
        learned[w] = (learned[w] ?: 0) + 1
        if (learned.size > MAX_LEARNED) {
            // Forget the least-used words first.
            learned.entries.sortedBy { it.value }.take(learned.size - MAX_LEARNED).forEach { learned.remove(it.key) }
        }
    }

    fun forgetLearned() = learned.clear()

    fun isKnown(word: String): Boolean {
        val w = word.lowercase()
        return w in rank || w in personal || (learned[w] ?: 0) >= 2
    }

    /** Up to [limit] completions of [prefix], best first, in the prefix's capitalisation. */
    fun complete(prefix: String, limit: Int = 2): List<String> {
        if (prefix.isEmpty() || !prefix.all { it.isLetter() || it == '\'' }) return emptyList()
        val p = prefix.lowercase()
        val scores = HashMap<String, Double>()
        fun add(w: String, s: Double) {
            if (w.length > p.length && w.startsWith(p)) scores[w] = (scores[w] ?: 0.0) + s
        }
        personal.keys.forEach { add(it, 6.0) }
        learned.forEach { (w, n) -> if (n >= 2) add(w, 2.0 + minOf(n, 20) / 5.0) }
        rank.forEach { (w, i) -> add(w, 1.0 + 2.0 * (1.0 - i.toDouble() / size)) }
        return scores.entries
            .sortedWith(compareByDescending<Map.Entry<String, Double>> { it.value }.thenBy { it.key.length })
            .take(limit)
            .map { matchCase(prefix, personal[it.key] ?: it.key) }
    }

    companion object {
        const val MAX_LEARNED = 3000

        /** "Hel" -> "Hello", "HEL" -> "HELLO", "hel" -> "hello"; keeps capitals of personal words. */
        fun matchCase(typed: String, word: String): String = when {
            typed.length > 1 && typed.all { !it.isLetter() || it.isUpperCase() } -> word.uppercase()
            typed.firstOrNull()?.isUpperCase() == true -> word.replaceFirstChar { it.uppercaseChar() }
            else -> word
        }

        /** Damerau-Levenshtein distance (optimal string alignment), for autocorrect confidence. */
        fun distance(a: String, b: String): Int {
            val x = a.lowercase()
            val y = b.lowercase()
            val d = Array(x.length + 1) { IntArray(y.length + 1) }
            for (i in 0..x.length) d[i][0] = i
            for (j in 0..y.length) d[0][j] = j
            for (i in 1..x.length) for (j in 1..y.length) {
                val cost = if (x[i - 1] == y[j - 1]) 0 else 1
                d[i][j] = minOf(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + cost)
                if (i > 1 && j > 1 && x[i - 1] == y[j - 2] && x[i - 2] == y[j - 1]) d[i][j] = minOf(d[i][j], d[i - 2][j - 2] + 1)
            }
            return d[x.length][y.length]
        }

        /**
         * Whether a spelling fix is safe to apply automatically when the writer presses space:
         * a word of three letters or more, the fix within two edits (one for short words), and
         * the same first letter unless the fix only swaps two letters.
         */
        fun confidentFix(typed: String, fix: String): Boolean {
            if (typed.length < 3 || fix.isBlank() || fix.contains(' ')) return false
            val dist = distance(typed, fix)
            val max = if (typed.length <= 4) 1 else 2
            if (dist == 0 || dist > max) return false
            return typed[0].equals(fix[0], ignoreCase = true) || dist == 1
        }
    }
}

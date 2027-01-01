package app.writiq.live

import app.writiq.engine.Category
import app.writiq.engine.Issue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LiveEditTest {
    private fun issue(text: String, original: String, replacement: String, occurrence: Int = 0): Issue {
        var start = text.indexOf(original)
        repeat(occurrence) { start = text.indexOf(original, start + 1) }
        return Issue("id", start, start + original.length, Category.Correctness, "spelling", "rule", "", "", null, original, listOf(replacement))
    }

    @Test
    fun changesOnlyTheSecondOccurrenceAfterAnEmoji() {
        val text = "🙂 I recieved the file. I recieved the file."
        val edit = liveEdit(text, issue(text, "recieved", "received", occurrence = 1), text.length, text.length)!!
        assertEquals("🙂 I recieved the file. I received the file.", edit.text)
        assertEquals(edit.text.length, edit.selectionEnd)
    }

    @Test
    fun keepsTheCaretOnTheSameCharacter() {
        val text = "She go to the office every day."
        val go = issue(text, "go", "goes")
        assertEquals(2, liveEdit(text, go, 2, 2)!!.selectionStart)
        assertEquals(4, liveEdit(text, go, 4, 4)!!.selectionStart)
        assertEquals("the caret inside the word moves to its end", 8, liveEdit(text, go, 5, 5)!!.selectionStart)
        assertEquals("the caret after the word stays after it", 8, liveEdit(text, go, 6, 6)!!.selectionStart)
        assertEquals(text.length + 2, liveEdit(text, go, text.length, text.length)!!.selectionStart)
        assertEquals("an unknown caret goes to the end", text.length + 2, liveEdit(text, go, -1, -1)!!.selectionStart)
    }

    @Test
    fun keepsASelectedRange() {
        val text = "I recieved the file today."
        val edit = liveEdit(text, issue(text, "I recieved", "I got"), text.indexOf("file"), text.indexOf(" today"))!!
        assertEquals("file", edit.text.substring(edit.selectionStart, edit.selectionEnd))
    }

    @Test
    fun refusesWhenTheTextMovedOn() {
        val recieved = issue("I recieved it.", "recieved", "received")
        assertNull(liveEdit("Oh, I recieved it.", recieved, 0, 0))
        assertNull(liveEdit("I", recieved, 0, 0))
        assertNull(liveEdit("I recieved it.", recieved.copy(replacements = emptyList()), 0, 0))
    }

    @Test
    fun readsBackWhatTheAppDid() {
        assertEquals(ApplyResult.Applied, applyResult("teh", "the", "the"))
        assertEquals(ApplyResult.Waiting, applyResult("teh", "the", "teh"))
        assertEquals(ApplyResult.Changed, applyResult("teh", "the", "the cat"))
    }

    @Test
    fun inlineObjectsCountAsFormatting() {
        assertTrue(hasFormatting("Hello \uFFFC there"))
        assertFalse(hasFormatting("Hello 🙂 there"))
    }
}

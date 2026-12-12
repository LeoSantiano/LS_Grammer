package app.writiq.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuggestTest {
    private val common = listOf("the", "thank", "thanks", "question", "questions", "quick", "please", "meeting", "tomorrow", "received")

    @Test fun completesCommonWordsInOrder() {
        val s = Suggest(common)
        assertEquals(listOf("thank", "thanks"), s.complete("tha"))
        assertEquals("questions", s.complete("quest").last())
    }

    @Test fun followsTheTypedCapitalisation() {
        val s = Suggest(common)
        assertEquals("Please", s.complete("Pl").first())
        assertEquals("PLEASE", s.complete("PL").first())
    }

    @Test fun personalWordsWinAndKeepTheirCapitals() {
        val s = Suggest(common)
        s.setPersonal(listOf("Writiq"))
        assertEquals("Writiq", s.complete("wri").first())
    }

    @Test fun learnedWordsNeedTwoUses() {
        val s = Suggest(common)
        s.learn("quokka")
        assertFalse(s.isKnown("quokka"))
        assertTrue(s.complete("quo").isEmpty())
        s.learn("quokka")
        assertTrue(s.isKnown("quokka"))
        assertEquals("quokka", s.complete("quo").first())
    }

    @Test fun neverCompletesNonWords() {
        val s = Suggest(common)
        assertTrue(s.complete("").isEmpty())
        assertTrue(s.complete("12").isEmpty())
    }

    @Test fun autocorrectOnlyWhenTheFixIsClose() {
        assertTrue(Suggest.confidentFix("teh", "the"))        // swapped letters
        assertTrue(Suggest.confidentFix("recieve", "receive"))
        assertTrue(Suggest.confidentFix("tomorow", "tomorrow"))
        assertFalse(Suggest.confidentFix("im", "I'm"))        // too short to be sure
        assertFalse(Suggest.confidentFix("cat", "dog"))       // too far
        assertFalse(Suggest.confidentFix("alot", "a lot"))    // splits a word: offer, don't force
        assertFalse(Suggest.confidentFix("there", "there"))
    }

    @Test fun distanceCountsTranspositionsAsOne() {
        assertEquals(1, Suggest.distance("teh", "the"))
        assertEquals(1, Suggest.distance("recieve", "receive"))
        assertEquals(2, Suggest.distance("tomrow", "tomorrow"))
        assertEquals(0, Suggest.distance("Same", "same"))
    }

    @Test fun matchCase() {
        assertEquals("Hello", Suggest.matchCase("Hel", "hello"))
        assertEquals("HELLO", Suggest.matchCase("HEL", "hello"))
        assertEquals("hello", Suggest.matchCase("hel", "hello"))
    }
}

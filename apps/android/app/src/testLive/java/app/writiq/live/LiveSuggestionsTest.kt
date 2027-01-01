package app.writiq.live

import android.text.InputType
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LiveSuggestionsTest {
    @Test
    fun acceptsStandardWritingFields() {
        assertTrue(supportsWritingSuggestions(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE))
        assertTrue(supportsWritingSuggestions(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE))
    }

    @Test
    fun excludesPasswordNumericAndOptedOutFields() {
        val text = InputType.TYPE_CLASS_TEXT
        assertFalse(supportsWritingSuggestions(text or InputType.TYPE_TEXT_VARIATION_PASSWORD))
        assertFalse(supportsWritingSuggestions(text or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD))
        assertFalse(supportsWritingSuggestions(text or InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD))
        assertFalse(supportsWritingSuggestions(text or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS))
        assertFalse(supportsWritingSuggestions(text or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS))
        assertFalse(supportsWritingSuggestions(InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_VARIATION_PASSWORD))
        assertFalse(supportsWritingSuggestions(InputType.TYPE_NULL))
    }
}

package io.github.anshuman13.tilework

import androidx.compose.ui.text.SpanStyle
import org.junit.Assert.assertEquals
import org.junit.Test

class HighlightTest {
    private fun words(text: String, query: String) =
        marked(text, query, SpanStyle()).spanStyles.map { text.substring(it.start, it.end) }

    @Test fun marksEveryPlaceOfEveryWord() {
        assertEquals(listOf("Plan", "plan", "Gar"), words("Plan the plants in the Garden", " plan  gar "))
    }

    @Test fun marksNothingWithoutAQuery() {
        assertEquals(emptyList<String>(), words("Garden plan", "  "))
    }
}

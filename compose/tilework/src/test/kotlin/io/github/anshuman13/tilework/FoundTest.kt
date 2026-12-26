package io.github.anshuman13.tilework

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class FoundTest {
    private fun line(text: String, query: String) = foundLine(text, query)?.let { text.substring(it) }

    private fun word(text: String, query: String) = foundWord(text, query)?.let { text.substring(it) }

    @Test fun theFirstLineWithAWordOfTheSearchIsFound() {
        val text = "Two rates apply.\nThe tax is 25 percent.\nTax again."
        assertEquals("The tax is 25 percent.", line(text, "tax"))
        assertEquals("Økt TAXES here", line("First\n   Økt TAXES here  \nlast tax", "tax"))
        assertNull(line(text, "invoice"))
        assertNull(line(text, " "))
    }

    @Test fun aWordIsFoundInAnyCase() {
        assertEquals("Tax", word("The Tax line", "tax"))
        assertNull(word("The line", "tax"))
    }

    @Test fun onlyTheFirstBlockWithTheWordHasIt() {
        val blocks = parseMarkdown("# Rates\n\n- one\n- the **tax** line\n\nMore tax\n")
        val item = (blocks[1] as MdBlock.Items).items[1].first()
        assertEquals(item, foundBlock(blocks, "tax rates"))
        assertNull(foundBlock(blocks, "invoice"))
    }
}

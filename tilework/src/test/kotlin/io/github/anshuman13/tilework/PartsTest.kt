package io.github.anshuman13.tilework

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PartsTest {
    @Test fun aTypedNumberStaysInTheRange() {
        assertEquals(7, numberIn("7", 0..10))
        assertEquals(10, numberIn("99999999999", 0..10))
        assertEquals(-5, numberIn("-9", -5..5))
        assertEquals(10, numberIn("9".repeat(30), 0..10))
        assertEquals(-5, numberIn("-" + "9".repeat(30), -5..5))
        assertNull(numberIn("-", -5..5))
        assertNull(numberIn("", 0..10))
    }

    @Test fun initialsComeFromTheFirstAndLastWord() {
        assertEquals("MB", initials("  mira van  berg "))
        assertEquals("M", initials("Mira"))
        assertEquals("", initials(" "))
    }

    @Test fun aTreeShowsOnlyWhatIsOpen() {
        val nodes = listOf(TreeNode("a", "A", listOf(TreeNode("b", "B", listOf(TreeNode("c", "C"))))))
        fun rows(vararg open: String) = treeRows(nodes, open.toSet()).map { it.node.id to it.depth }
        assertEquals(listOf("a" to 0), rows("b"))
        assertEquals(listOf("a" to 0, "b" to 1, "c" to 2), rows("a", "b"))
    }

    @Test fun aColumnIsAsWideAsItsLongestWord() {
        assertEquals(listOf(200, 100, 100), shares(400, listOf(2f, 1f, 1f), listOf(80, 50, 90)))
        assertEquals(listOf(180, 90, 130), shares(400, listOf(2f, 1f, 1f), listOf(80, 50, 130)))
        assertEquals(listOf(100, 200), shares(300, listOf(1f, 1f), listOf(200, 400)))
    }
}

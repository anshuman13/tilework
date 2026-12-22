package io.github.anshuman13.tilework.gallery

import io.github.anshuman13.tilework.Contrast
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

private val COMPONENT = Regex("""@Composable\s+public fun (?:<[^>]+> )?([A-Z]\w*)\(""")

class GalleryTest {
    private val components = kotlin(File("../tilework/src/main/kotlin"))
        .flatMap { file -> COMPONENT.findAll(file).map { it.groupValues[1] } }.toSet()
    private val pages = GROUPS.flatMap { it.pages }
    private val covered = pages.flatMap { it.covers }

    private fun kotlin(dir: File) = dir.walkTopDown().filter { it.extension == "kt" }.map { it.readText() }.toList()

    @Test fun everyComponentHasAPage() {
        assertTrue("Too few components found: $components", components.size > 80)
        assertEquals("Public components without a page", emptySet<String>(), components - covered.toSet())
        assertEquals("Pages for something that is gone", emptySet<String>(), covered.toSet() - components)
        assertEquals("On two pages", emptySet<String>(), covered.groupBy { it }.filterValues { it.size > 1 }.keys)
    }

    @Test fun everyPageDrawsWhatItNames() {
        val code = kotlin(File("src/main/kotlin")).joinToString("\n")
        val unused = covered.filterNot { Regex("""(?<!fun )\b$it(\(| \{)""").containsMatchIn(code) }
        assertEquals(emptyList<String>(), unused)
    }

    @Test fun accentsAreReadable() = ACCENTS.forEach {
        assertEquals("${it.name}, dark", emptyList<Any>(), Contrast.check(it.dark))
        assertEquals("${it.name}, light", emptyList<Any>(), Contrast.check(it.light))
    }
}

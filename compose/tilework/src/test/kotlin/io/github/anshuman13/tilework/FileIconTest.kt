package io.github.anshuman13.tilework

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class FileIconTest {
    private fun icon(name: String) = fileKindOf(name).icon

    @Test fun aNameGivesTheIcon() {
        assertEquals("python", icon("src/main.PY"))
        assertEquals("test-ts", icon("walk.test.ts"))
        assertEquals("vite", icon("vite.config.ts"))
        assertEquals("book", icon("docs/README.md"))
        assertEquals("config", icon(".env.local"))
        assertEquals("file", icon("no-ending"))
    }

    @Test fun aFolderHasTheColourOfItsName() {
        assertEquals(folderColor("docs"), folderColor("Wiki"))
        assertNotEquals(folderColor("docs"), folderColor("garden"))
    }

    @Test fun everyIconIsThere() {
        val kinds = FileNames.files.map { it.gives } + FileNames.file
        val missing = kinds.filterNot { if (it.glyph) it.icon in FileNames.glyphs else it.icon in Codicons.codepoints }
        assertTrue("$missing", missing.isEmpty())
        assertTrue(FileNames.glyphs.keys.containsAll(listOf("folder", "folder-open")))
    }
}

package io.github.anshuman13.tilework

import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MarkdownModelTest {
    @Test
    fun parsesBlocks() {
        val b = parseMarkdown(
            "# Title\n\nSome **bold** and `code`.\n\n- a\n- b\n\n1. one\n2. two\n\n```kotlin\nval x = 1\n```\n\n> " +
                "quote\n\n---"
        )
        assertEquals(
            listOf("Heading", "Para", "Items", "Items", "Code", "Quote", "Rule"),
            b.map { it::class.simpleName },
        )
        val code = b[4] as MdBlock.Code
        assertEquals("kotlin", code.lang)
        assertEquals("val x = 1", code.text)
        assertEquals(false, (b[2] as MdBlock.Items).ordered)
        assertEquals(2, (b[3] as MdBlock.Items).items.size)
    }

    @Test
    fun marksUnclosedFences() {
        assertEquals(true, (parseMarkdown("```mermaid\nflowchart TD\n```").single() as MdBlock.Code).closed)
        assertEquals(false, (parseMarkdown("```mermaid\nflowchart TD\nA-->B").single() as MdBlock.Code).closed)
    }

    @Test
    fun parsesInlineStyles() {
        val p = parseMarkdown("a *em* **st** ~~gone~~ [site](https://x.dev) `c`").single() as MdBlock.Para
        assertEquals(
            listOf("Text", "Emph", "Text", "Strong", "Text", "Strike", "Text", "Link", "Text", "Code"),
            p.inlines.map { it::class.simpleName },
        )
        assertEquals("a em st gone site c", plainText(p.inlines))
    }

    @Test
    fun parsesTablesWithHeader() {
        val t = parseMarkdown("| A | B |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |").single() as MdBlock.Table
        assertEquals(listOf("A", "B"), t.header.map { plainText(it) })
        assertEquals(2, t.rows.size)
        assertEquals("4", plainText(t.rows[1][1]))
    }

    @Test
    fun unsafeLinksAndImagesLoseTheirTarget() {
        val p = parseMarkdown(
            "[x](javascript:alert(1)) ![pic](https://a/b.png) ![local](/etc/passwd)"
        ).single() as MdBlock.Para
        val links = p.inlines.filterIsInstance<Inline.Link>()
        assertEquals(listOf("https://a/b.png"), links.map { it.url })
        assertTrue(plainText(p.inlines).contains("local"))
    }

    @Test
    fun linksToFilePathsKeepTheirTarget() {
        for (dest in listOf(
            "docs/plan.md",
            "/srv/notes/docs/plan.md",
            "~/notes/docs/plan.md"
        )) {
            val p = parseMarkdown("[plan]($dest)").single() as MdBlock.Para
            assertEquals(listOf(dest), p.inlines.filterIsInstance<Inline.Link>().map { it.url })
        }
        val p = parseMarkdown("[x](javascript:alert(1))").single() as MdBlock.Para
        assertTrue(p.inlines.none { it is Inline.Link })
    }

    @Test
    fun nestedListItemsKeepTheirBlocks() {
        val l = parseMarkdown("- a\n  - b\n- c").single() as MdBlock.Items
        assertEquals(2, l.items.size)
        assertEquals(2, l.items[0].size)
    }

    @Test
    fun hiddenSchemesLoseTheirTarget() {
        for (dest in listOf("javascript%3Aalert(1)", "file:///etc/hosts", "//example.com/a", "")) {
            val p = parseMarkdown("[x]($dest)").single() as MdBlock.Para
            assertTrue(dest, p.inlines.none { it is Inline.Link })
        }
    }

    @Test
    fun linkTargetsDecode() {
        assertEquals("docs/æble.md", decodedTarget("docs/%C3%A6ble.md"))
        assertEquals("a+b.md", decodedTarget("a+b.md"))
        assertEquals("100%", decodedTarget("100%"))
    }

    private fun links(src: String, onLink: ((String) -> Unit)?): List<LinkAnnotation> {
        val p = parseMarkdown(src).single() as MdBlock.Para
        val text = annotate(p.inlines, SpanStyle(), TextLinkStyles(), onLink) { it.endsWith(".md") }
        return text.getLinkAnnotations(0, text.length).map { it.item }
    }

    @Test
    fun linksCallTheHandler() {
        val got = mutableListOf<String>()
        links("[site](https://example.com) [plan](docs/%C3%A6ble.md) `notes.md` `val x`") { got += it }
            .forEach { it.linkInteractionListener!!.onClick(it) }
        assertEquals(listOf("https://example.com", "docs/æble.md", "notes.md"), got)
    }

    @Test
    fun onlyWebLinksWorkWithoutAHandler() {
        val all = links("[site](https://example.com) [plan](docs/plan.md) `notes.md`", null)
        assertEquals(listOf("https://example.com"), all.map { (it as LinkAnnotation.Url).url })
        assertNull(all.single().linkInteractionListener)
    }
}

package io.github.anshuman13.tilework

import io.github.anshuman13.tilework.tokens.DocsGen
import io.github.anshuman13.tilework.tokens.DocsGen.Companion.front
import io.github.anshuman13.tilework.tokens.DocsGen.Companion.list
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

private val HEADINGS = listOf(
    "When to use",
    "When not to use",
    "Example",
    "Variants",
    "States",
    "Do and don't",
    "Accessibility",
    "API"
)
private val GROUPS = listOf(
    "Actions",
    "Input",
    "Navigation",
    "Content",
    "Feedback",
    "Overlays",
    "Layout"
)

/** The pages in docs/components, which the site reads. */
class DocsTest {
    private val dir = File("../docs/components")
    private val pages = dir.listFiles { file -> file.extension == "md" }.orEmpty()
        .associate { it.nameWithoutExtension to it.readText() }
    private val docs = DocsGen(File("src/main/kotlin"), File("src/samples/kotlin"))
    private val named = pages.values.flatMap { front(it).list("names") }.toSet()

    @Test fun pagesAreWhatTheCodeSays() = pages.forEach { (slug, text) ->
        assertEquals("$slug.md is old. Run ./gradlew :tilework:generateDocs", docs.page(text), text)
    }

    @Test fun everyComponentHasAPage() {
        val components = docs.items.filterValues { items -> items.any { it.component } }.keys
        assertTrue("Too few components found: ${components.size}", components.size > 80)
        assertEquals("Public components without a page", emptySet<String>(), components - named)
    }

    @Test fun indexListsEveryPageOnce() {
        val index = Json.parseToJsonElement(dir.resolve("index.json").readText()).jsonArray
            .map { it.jsonPrimitive.content }
        assertEquals(index.distinct(), index)
        assertEquals(pages.keys.sorted(), index.sorted())
        val groups = index.map { GROUPS.indexOf(front(pages.getValue(it))["group"]) }
        assertEquals("The index is not in the order of the groups", groups.sorted(), groups)
        assertEquals("Groups with a page", GROUPS.indices.toList(), groups.distinct())
    }

    @Test fun pagesHaveTheSameShape() = pages.forEach { (slug, text) ->
        val front = front(text)
        assertEquals(slug, listOf("title", "group", "summary", "names", "related", "since"), front.keys.toList())
        assertTrue("$slug: group ${front["group"]}", front["group"] in GROUPS)
        assertEquals("$slug: related", emptyList<String>(), front.list("related").filter { it !in pages || it == slug })
        val headings = Regex("""(?m)^## (.+)$""").findAll(text).map { it.groupValues[1] }.toList()
        assertEquals("$slug: headings", HEADINGS.filter { it in headings }, headings)
        assertTrue("$slug has no Example", "Example" in headings && "<!-- code: " in text)
        assertTrue("$slug has an em dash", '\u2014' !in text)
    }

    @Test fun everyExampleHasItsPicture() = pages.forEach { (slug, text) ->
        val above = Regex("""(?m)^(.*)\n\n<!-- code: """).findAll(text).map { it.groupValues[1] }.toList()
        assertTrue("$slug: ${above.firstOrNull()}", above.first().endsWith("(images/$slug-example-light.png)"))
        assertEquals("$slug: no picture above the code", emptyList<String>(), above.filterNot { it.startsWith("![") })
    }

    @Test fun linksAndPicturesExist() {
        val used = pages.flatMap { (slug, text) ->
            Regex("""]\(([^)]+)\)""").findAll(text).map { slug to it.groupValues[1] }
        }.filter { "://" !in it.second }
        val gone = used.filterNot { dir.resolve(it.second.substringBefore('#')).exists() }
        assertEquals("Links to nothing", emptyList<Any>(), gone)
        val light = used.map { it.second }.filter { it.startsWith("images/") }.toSet()
        val files = dir.resolve("images").list().orEmpty().map { "images/$it" }.toSet()
        assertEquals("Pictures", light + light.map { it.replace("-light.png", "-dark.png") }, files)
    }
}

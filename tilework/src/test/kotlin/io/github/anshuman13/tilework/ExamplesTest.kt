package io.github.anshuman13.tilework

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** Dokka does not say when an example is missing, nor when it shows another component. */
class ExamplesTest {
    private val component =
        Regex("""((?:/\*\*(?:(?!\*/)[\s\S])*\*/)?)\n(?:@.*\n)*@Composable\npublic fun ([A-Z]\w*)\(""")
    private val link = Regex("""@sample io\.github\.anshuman13\.tilework\.samples\.(\w+)Sample\b""")
    private val example = Regex("""internal fun (\w+)Sample\(\) \{\n([\s\S]*?)\n\}\n""")

    private fun code(dir: String) =
        File(dir).walkTopDown().filter { it.extension == "kt" }.map { it.readText() }.toList()

    @Test
    fun everyComponentHasAnExampleWithAPreview() {
        val samples = code("src/samples/kotlin")
        val bodies = samples.flatMap { example.findAll(it) }.associate { it.groupValues[1] to it.groupValues[2] }
        val components = code("src/main/kotlin").flatMap { component.findAll(it) }.map { it.groupValues }
        assertTrue("Too few components found: ${components.size}", components.size > 80)
        val bad = components.filter { (_, doc, name) ->
            val body = link.find(doc)?.groupValues?.get(1)?.let(bodies::get)
            body == null || !Regex("""\b$name\b""").containsMatchIn(body)
        }
        assertEquals("Without an example that shows it", emptyList<String>(), bad.map { it[2] })
        val previewed = samples.joinToString("\n")
        val hidden = bodies.keys.filter { "fun ${it}Preview() = Framed { ${it}Sample() }" !in previewed }
        assertEquals("Examples without a preview", emptyList<String>(), hidden)
    }
}

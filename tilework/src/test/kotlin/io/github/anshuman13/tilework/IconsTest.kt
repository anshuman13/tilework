package io.github.anshuman13.tilework

import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class IconsTest {
    @Test fun everyIconNameInTheComponentsIsInTheMap() {
        val call = Regex("""\bicon\s*=\s*([^\n]{0,80})|\b(?:TileworkIcon|IconBtn|Fab)\(([^\n]{0,80})""")
        val name = Regex("\"([a-z][a-z0-9-]*)\"")
        val used = File("src/main/kotlin").walkTopDown().filter { it.extension == "kt" }.flatMap { f ->
            call.findAll(f.readText()).flatMap { m ->
                name.findAll(m.groupValues.drop(1).joinToString(" ")).map { f.name to it.groupValues[1] }
            }
        }.toList()
        assertTrue("$used", used.size > 5)
        val missing = used.filter { it.second !in Codicons.codepoints && it.second !in Codicons.lines }
        assertTrue("not in the icon map: $missing", missing.isEmpty())
    }
}

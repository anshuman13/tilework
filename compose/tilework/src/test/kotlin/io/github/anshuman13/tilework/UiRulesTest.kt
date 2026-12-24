package io.github.anshuman13.tilework

import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class UiRulesTest {
    private val dir = File("src/main/kotlin")

    private fun lines() = dir.walkTopDown()
        .filter { it.extension == "kt" && it.name != "Codicons.kt" && it.name != "Tokens.kt" }
        .flatMap { f -> f.readLines().mapIndexed { i, l -> Triple(f, i, l) } }
        .toList()

    private fun fails(rule: String, bad: List<Triple<File, Int, String>>) =
        assertTrue("$rule: ${bad.map { "${it.first.name}:${it.second + 1}" }}", bad.isEmpty())

    @Test fun textIsNeverFaint() {
        fails(
            "Text coloured fgFaint",
            lines().filter {
                Regex("""\bText\(""").containsMatchIn(it.third) && it.third.contains("color = palette.fgFaint")
            }
        )
    }

    @Test fun textBackgroundsHaveNoAlpha() {
        val faded = Regex("""val (\w+) = .*\.copy\(alpha""")
        val bad = lines().groupBy { it.first }.flatMap { (_, ls) ->
            val names = ls.mapNotNull { faded.find(it.third)?.groupValues?.get(1) }
            ls.filter { l ->
                val bg = l.third.substringAfter("SpanStyle(", "").substringAfter("background = ", "")
                bg.contains(".copy(alpha") || names.any { Regex("""\b$it\b""").containsMatchIn(bg) }
            }
        }
        fails("Text background with .copy(alpha", bad)
    }

    // Work going on shows with WorkArc, which moves only its layer at a low frame rate, or with a mark that changes
    // once a second (rememberBeat). Only the spinner of a short load draws every frame.
    private val everyFrame = Regex(
        """\b(?:rememberInfiniteTransition|infiniteRepeatable|InfiniteTransition|withInfiniteAnimationFrame\w*|""" +
            """CircularProgressIndicator|Spinner)\b"""
    )
    private val mayDrawEveryFrame = setOf("Badges.kt", "Data.kt", "Components.kt")

    // A progress bar without a value moves for ever.
    private val barWithoutValue = Regex("""\bLinearProgressIndicator\((?!\s*\{)""")

    @Test fun nothingElseDrawsEveryFrame() {
        val code = lines().filter { !it.third.trimStart().startsWith("//") }
        fails(
            "Endless animation (use WorkArc, or read rememberBeat while drawing)",
            code.filter { it.first.name !in mayDrawEveryFrame && everyFrame.containsMatchIn(it.third) }
        )
        val bars = dir.walkTopDown().filter { it.extension == "kt" && barWithoutValue.containsMatchIn(it.readText()) }
        assertTrue("Progress bar without a value: ${bars.toList()}", bars.none())
    }

    // A poll or timer in a LaunchedEffect goes on in the background; WhileStarted stops it.
    @Test fun repeatingTimersStopOutOfSight() {
        // `held` lasts as long as a drag, `tails` as long as a fade.
        val loop = Regex("""LaunchedEffect\([^\n]*\) \{\s*(?:while \((?!held|tails)|repeat\()""")
        assertTrue(loop.containsMatchIn("LaunchedEffect(Unit) {\n    while (true) {\n        delay(MINUTE_MS)"))
        val bad = dir.walkTopDown().filter { it.extension == "kt" && loop.containsMatchIn(it.readText()) }
        assertTrue("Repeating LaunchedEffect (use WhileStarted): ${bad.map { it.name }.toList()}", bad.none())
    }
}

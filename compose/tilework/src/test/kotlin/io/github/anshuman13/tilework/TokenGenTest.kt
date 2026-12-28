package io.github.anshuman13.tilework

import io.github.anshuman13.tilework.tokens.TokenGen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class TokenGenTest {
    private val tokens = File("../tokens")

    private fun committed(path: String) = File("src/main/kotlin", path).readText()

    @Test fun headersHoldTheHashOfTheSources() {
        val hashes = listOf(
            TokenGen.sha256(tokens.resolve("colours.json"), tokens.resolve("docs.json")),
            TokenGen.sha256(tokens.resolve("colours.json")),
            TokenGen.sha256(tokens.resolve("colours.json"), tokens.resolve("themes.json")),
            TokenGen.sha256(
                tokens.resolve("sizes.json"),
                tokens.resolve("shared-sizes.json"),
                tokens.resolve("docs.json")
            ),
            TokenGen.sha256(tokens.resolve("codicon.css"), tokens.resolve("lucide.json"), tokens.resolve("icons.json")),
            TokenGen.sha256(tokens.resolve("shapes.json")),
            TokenGen.sha256(tokens.resolve("shapes.json")),
            TokenGen.sha256(tokens.resolve("files.json"), *TokenGen.glyphs(tokens).toTypedArray()),
        )
        TokenGen.OUTPUTS.zip(hashes).forEach { (path, hash) ->
            assertTrue("$path is old. Run ./gradlew generateTokens", "// SHA-256 $hash\n" in committed(path))
        }
    }

    @Test fun committedFilesAreWhatTheGeneratorWrites() {
        TokenGen.generate(tokens).forEach { (path, text) ->
            assertEquals("Run ./gradlew generateTokens", text, committed(path))
        }
    }
}

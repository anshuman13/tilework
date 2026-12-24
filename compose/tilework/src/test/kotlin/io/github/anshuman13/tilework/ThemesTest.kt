package io.github.anshuman13.tilework

import androidx.compose.ui.graphics.Color
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.Themes
import org.junit.Assert.assertEquals
import org.junit.Test

class ThemesTest {
    @Test fun allTwelvePalettesAreReadable() {
        assertEquals(listOf("Rose", "Blue", "Violet", "Teal", "Orange", "Graphite"), Themes.all.map { it.name })
        for (theme in Themes.all) {
            assertEquals("${theme.name}, light", emptyList<LowContrast>(), Contrast.check(theme.light))
            assertEquals("${theme.name}, dark", emptyList<LowContrast>(), Contrast.check(theme.dark))
        }
    }

    @Test fun roseIsTheDefault() {
        assertEquals(LightColors, Themes.Rose.light)
        assertEquals(DarkColors, Themes.Rose.dark)
    }

    @Test fun yourOwnThemeTakesBothAccents() {
        val pine = Color(0xFF00664B)
        val mint = Color(0xFF7FD6B4)
        val own = Themes.of("Garden", light = pine, dark = mint)
        assertEquals("Garden", own.name)
        assertEquals(pine to mint, own.light.accent to own.light.inversePrimary)
        assertEquals(mint to pine, own.dark.accent to own.dark.inversePrimary)
    }
}

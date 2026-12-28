package io.github.anshuman13.tilework

import androidx.compose.ui.graphics.Color
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.Themes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class ThemesTest {
    @Test fun idsFindTheirTheme() {
        val ids = listOf("violet", "rose", "blue", "teal", "orange", "linear", "ink")
        assertEquals(ids, Themes.all.map { it.id })
        assertEquals(Themes.all, ids.map(Themes::byId))
        assertEquals(Themes.Linear, Themes.byId("graphite"))
        assertEquals(null, Themes.byId("Rose"))
    }

    @Test fun aThemeIsMoreThanAnAccent() {
        for (theme in Themes.all - Themes.Violet) {
            for ((own, violet) in listOf(theme.light to LightColors, theme.dark to DarkColors)) {
                assertNotEquals(theme.name, violet.accent, own.accent)
                assertNotEquals(theme.name, violet.selected, own.selected)
                assertNotEquals(theme.name, violet.bg, own.bg)
                assertNotEquals(theme.name, violet.fgMuted, own.fgMuted)
            }
        }
    }

    @Test fun everyPaletteIsReadable() {
        for (theme in Themes.all) {
            assertEquals("${theme.name}, light", emptyList<LowContrast>(), Contrast.check(theme.light))
            assertEquals("${theme.name}, dark", emptyList<LowContrast>(), Contrast.check(theme.dark))
        }
    }

    @Test fun onlyTheFirstThemeHasTheUsualShape() {
        assertEquals(listOf(Themes.Violet), Themes.all.filter { it.shape == TileworkShape() })
    }

    @Test fun violetIsTheDefault() {
        assertEquals(LightColors, Themes.Violet.light)
        assertEquals(DarkColors, Themes.Violet.dark)
    }

    @Test fun yourOwnThemeTakesBothAccents() {
        val pine = Color(0xFF00664B)
        val mint = Color(0xFF7FD6B4)
        val own = Themes.of("Garden", light = pine, dark = mint)
        assertEquals("Garden", own.name)
        assertEquals(pine to mint, own.light.accent to own.light.inversePrimary)
        assertEquals(mint to pine, own.dark.accent to own.dark.inversePrimary)
        assertEquals("the main button", pine to mint, own.light.primary to own.dark.primary)
        for (c in listOf(own.light, own.dark)) {
            assertEquals(setOf(c.accent), setOf(c.textPrimary, c.borderStrongPrimary, c.borderFocus))
            assertEquals(c.accentSoft, c.backgroundPrimary)
            assertEquals(setOf(c.selected), setOf(c.backgroundStrongPrimary, c.backgroundSelected))
        }
        assertNotEquals(LightColors.borderPrimary, own.light.borderPrimary)
        assertEquals("light text on pine", LightColors.onPrimary, own.light.onPrimary)
        assertEquals("dark text on mint", DarkColors.surface, own.dark.onPrimary)
    }
}

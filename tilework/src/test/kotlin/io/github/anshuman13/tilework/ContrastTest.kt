package io.github.anshuman13.tilework

import androidx.compose.ui.graphics.Color
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ContrastTest {
    @Test fun bothPalettesPass() {
        assertEquals(emptyList<LowContrast>(), Contrast.check(DarkColors))
        assertEquals(emptyList<LowContrast>(), Contrast.check(LightColors))
    }

    @Test fun aGreyAccentIsTooLow() {
        for (c in listOf(DarkColors, LightColors)) {
            val low = Contrast.check(c.copy(accent = Color(0xFF777777)))
            assertTrue("$low", low.any { it.text == "accent" && it.on == "surface" })
            assertTrue("$low", low.any { it.text == "accent" && it.on == "accent 10% over surface" })
            assertTrue("$low", low.any { it.text == "onPrimary" && it.on == "accent" })
            assertTrue("$low", low.all { it.text == "accent" || "accent" in it.on })
        }
    }

    @Test fun aChangedPageShowsThePairsThatWereLeftOut() {
        val low = Contrast.check(LightColors.copy(selected = Color(0xFFE0E0E0)))
        assertTrue("$low", low.any { it.text == "fgMuted" && it.on == "selected" })
    }

    @Test fun ratiosAreThoseOfWcag() {
        val white = listOf(255, 255, 255)
        assertEquals(21.0, Contrast.ratio(listOf(0, 0, 0), white), 0.0001)
        assertEquals(4.478, Contrast.ratio(listOf(0x77, 0x77, 0x77), white), 0.001)
    }
}

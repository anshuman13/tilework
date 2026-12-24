package io.github.anshuman13.tilework

import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import org.junit.Assert.assertEquals
import org.junit.Test

class RolesTest {
    @Test fun terminalColoursAreAllDifferent() {
        for (c in listOf(DarkColors, LightColors)) {
            val shown = with(c) {
                listOf(
                    ansi0, ansi1, ansi2, ansi3, ansi4, ansi5, ansi6, ansi7,
                    ansi8, ansi9, ansi10, ansi11, ansi12, ansi13, ansi14, ansi15
                )
            }
            assertEquals(16, shown.toSet().size)
        }
    }
}

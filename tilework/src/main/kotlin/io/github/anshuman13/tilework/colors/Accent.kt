package io.github.anshuman13.tilework.colors

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp

private const val SOFT = 0.06f

/**
 * This palette with your accent and a soft surface made from it. [inverse] is the accent on the snack, whose colours
 * are those of the other palette: give the accent you use there.
 */
public fun TileworkColors.withAccent(accent: Color, inverse: Color): TileworkColors {
    val soft = lerp(surface, accent, SOFT)
    return copy(accent = accent, accentSoft = soft, primaryContainer = soft, inversePrimary = inverse)
}

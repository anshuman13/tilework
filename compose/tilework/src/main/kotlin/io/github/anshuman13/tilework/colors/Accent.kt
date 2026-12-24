package io.github.anshuman13.tilework.colors

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.anshuman13.tilework.Contrast

private const val SOFT = 0.06f
private const val CHOSEN = 0.1f
private const val EDGE = 0.25f

/**
 * This palette with your accent in links and marks, on the main button, and in the soft and chosen surfaces.
 * [inverse] is the accent on the snack, whose colours are those of the other palette: give the accent you use there.
 */
public fun TileworkColors.withAccent(accent: Color, inverse: Color): TileworkColors {
    val soft = lerp(surface, accent, SOFT)
    return copy(
        accent = accent,
        primary = accent,
        // A pale accent takes dark text.
        onPrimary = listOf(LightColors.onPrimary, DarkColors.surface).maxBy { Contrast.ratio(it, accent) },
        accentSoft = soft,
        primaryContainer = soft,
        onPrimaryContainer = fg,
        selected = lerp(surface, accent, CHOSEN),
        borderPrimary = lerp(surface, accent, EDGE),
        borderStrongPrimary = accent,
        inversePrimary = inverse
    )
}

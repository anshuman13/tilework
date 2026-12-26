package io.github.anshuman13.tilework.colors

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.anshuman13.tilework.Contrast

private const val SOFT = 0.06f
private const val LEAST = 10
private const val MOST = 40
private const val STEP = 0.01f
private const val SHOWS = 1.25
private const val EDGE = 0.25f

/**
 * This palette with your accent in links and marks, on the main button, and in the soft and chosen surfaces.
 * [inverse] is the accent on the snack, whose colours are those of the other palette: give the accent you use there.
 */
public fun TileworkColors.withAccent(accent: Color, inverse: Color): TileworkColors {
    val soft = lerp(surface, accent, SOFT)
    // As little of the accent as a chosen row needs to show on every surface.
    val under = listOf(surface, groupCard, bg, containerLow, raised)
    val chosen = (LEAST..MOST).map { lerp(surface, accent, it * STEP) }
        .firstOrNull { row -> under.all { Contrast.ratio(row, it) >= SHOWS } } ?: lerp(surface, accent, EDGE)
    return copy(
        accent = accent,
        primary = accent,
        // A pale accent takes dark text.
        onPrimary = listOf(LightColors.onPrimary, DarkColors.surface).maxBy { Contrast.ratio(it, accent) },
        accentSoft = soft,
        primaryContainer = soft,
        onPrimaryContainer = fg,
        selected = chosen,
        borderPrimary = lerp(surface, accent, EDGE),
        borderStrongPrimary = accent,
        inversePrimary = inverse
    )
}

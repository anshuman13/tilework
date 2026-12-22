package io.github.anshuman13.tilework.gallery

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.anshuman13.tilework.colors.AvColors
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors

class Accent(val name: String, val dark: AvColors, val light: AvColors)

private fun AvColors.accented(color: Color, other: Color): AvColors {
    val soft = lerp(surface, color, 0.06f)
    return copy(accent = color, accentSoft = soft, primaryContainer = soft, inversePrimary = other)
}

private fun accent(name: String, dark: Color, light: Color) =
    Accent(name, DarkColors.accented(dark, light), LightColors.accented(light, dark))

val ACCENTS = listOf(
    Accent("Rose", DarkColors, LightColors),
    accent("Blue", DarkColors.hueSky, lerp(LightColors.hueBlue, Color.Black, 0.25f)),
    accent("Orange", DarkColors.hueOrange, LightColors.hueOrange),
    accent("Magenta", lerp(DarkColors.hueMagenta, Color.White, 0.15f), LightColors.hueMagenta),
)

package io.github.anshuman13.tilework.gallery

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.TileworkColors
import io.github.anshuman13.tilework.colors.withAccent

class Accent(val name: String, val dark: TileworkColors, val light: TileworkColors)

private fun accent(name: String, dark: Color, light: Color) =
    Accent(name, DarkColors.withAccent(dark, light), LightColors.withAccent(light, dark))

val ACCENTS = listOf(
    Accent("Rose", DarkColors, LightColors),
    accent("Blue", DarkColors.hueSky, lerp(LightColors.hueBlue, Color.Black, 0.25f)),
    accent("Orange", DarkColors.hueOrange, LightColors.hueOrange),
    accent("Magenta", lerp(DarkColors.hueMagenta, Color.White, 0.15f), LightColors.hueMagenta),
)

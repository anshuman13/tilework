package io.github.anshuman13.tilework.colors

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color

/** The colours of an app in light and dark, for `TileworkTheme`. Take one of [Themes] or make your own. */
@Immutable
public data class ThemeColors(
    /** The name people see where they pick a theme. */
    public val name: String,
    /** The colours of the light theme. */
    public val light: TileworkColors,
    /** The colours of the dark theme. */
    public val dark: TileworkColors
)

/**
 * Six ready themes. They differ only in their accent, and all of them pass
 * [Contrast.check][io.github.anshuman13.tilework.Contrast.check].
 */
@Suppress("MagicNumber")
public object Themes {
    /** The theme of an app that picks none. */
    public val Rose: ThemeColors = ThemeColors("Rose", LightColors, DarkColors)

    /** Blue links and marks. */
    public val Blue: ThemeColors = of("Blue", light = Color(0xFF1354E3), dark = Color(0xFF5AA7FF))

    /** Violet links and marks. */
    public val Violet: ThemeColors = of("Violet", light = Color(0xFF6D3BD1), dark = Color(0xFFAE92FF))

    /** Teal links and marks. */
    public val Teal: ThemeColors = of("Teal", light = Color(0xFF006E66), dark = Color(0xFF46D5C0))

    /** Orange links and marks. */
    public val Orange: ThemeColors = of("Orange", light = Color(0xFFAF3A0B), dark = Color(0xFFFF9D5C))

    /** Grey links and marks, for an app without a colour of its own. */
    public val Graphite: ThemeColors = of("Graphite", light = Color(0xFF404040), dark = Color(0xFFD4D4D4))

    /** The six themes, [Rose] first. */
    public val all: List<ThemeColors> = listOf(Rose, Blue, Violet, Teal, Orange, Graphite)

    /** Your own theme from two accents: a dark one for the [light] theme and a light one for the [dark] theme. */
    public fun of(name: String, light: Color, dark: Color): ThemeColors =
        ThemeColors(name, LightColors.withAccent(light, inverse = dark), DarkColors.withAccent(dark, inverse = light))
}

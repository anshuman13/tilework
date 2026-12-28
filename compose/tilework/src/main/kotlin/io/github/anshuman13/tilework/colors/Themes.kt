package io.github.anshuman13.tilework.colors

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import io.github.anshuman13.tilework.TileworkShape

/** The colours of an app in light and dark and the shape of its parts, for `TileworkTheme`. Take one of [Themes]. */
@Immutable
public data class ThemeColors(
    /** What an app keeps in its settings, such as "rose". It stays the same in later versions, on the desktop too. */
    public val id: String,
    /** The name people see where they pick a theme. */
    public val name: String,
    /** The colours of the light theme. */
    public val light: TileworkColors,
    /** The colours of the dark theme. */
    public val dark: TileworkColors,
    /** The sizes, corners and looks of the parts, in light and dark. */
    public val shape: TileworkShape = TileworkShape()
)

/**
 * The ready themes. Each has every colour for light and dark, and all of them pass
 * [Contrast.check][io.github.anshuman13.tilework.Contrast.check]. The colours of status, code and charts keep their
 * meaning.
 */
public object Themes {
    /** Violet links, marks and main button on violet greys: the theme of an app that picks none. */
    public val Violet: ThemeColors = ThemeColors("violet", "Violet", LightColors, DarkColors)

    /** Rose links, marks and main button on greys with a little rose. */
    public val Rose: ThemeColors = ThemeColors("rose", "Rose", roseLight, roseDark, roseShape)

    /** Blue links, marks and main button on greys with a little blue. */
    public val Blue: ThemeColors = ThemeColors("blue", "Blue", blueLight, blueDark, blueShape)

    /** Teal links, marks and main button on greys with a little teal. */
    public val Teal: ThemeColors = ThemeColors("teal", "Teal", tealLight, tealDark, tealShape)

    /** Orange links, marks and main button on greys with a little orange. */
    public val Orange: ThemeColors = ThemeColors("orange", "Orange", orangeLight, orangeDark, orangeShape)

    /** Indigo marks and main button on near-black or white, after the app Linear, with a shape of its own. */
    public val Linear: ThemeColors = ThemeColors(
        "linear",
        "Linear",
        linearLight,
        linearDark,
        linearShape
    )

    /** Black and white: no colour but for status, code and charts. */
    public val Ink: ThemeColors = ThemeColors("ink", "Ink", inkLight, inkDark, inkShape)

    /** Every theme, in the order a list shows them, [Violet] first. */
    public val all: List<ThemeColors> = listOf(Violet, Rose, Blue, Teal, Orange, Linear, Ink)

    /** The theme with this [id], or null when there is none. "graphite" gives [Linear], which took its place. */
    public fun byId(id: String): ThemeColors? = if (id == "graphite") Linear else all.find { it.id == id }

    /**
     * Your own theme from two accents: a dark one for the [light] theme and a light one for the [dark] theme. Its id is
     * its [name].
     */
    public fun of(name: String, light: Color, dark: Color): ThemeColors = ThemeColors(
        name,
        name,
        LightColors.withAccent(light, inverse = dark),
        DarkColors.withAccent(dark, inverse = light)
    )
}

package io.github.anshuman13.tilework

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import io.github.anshuman13.tilework.colors.CONTRAST_RULES
import io.github.anshuman13.tilework.colors.COPIED_COLOURS
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.TileworkColors
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.reflect.KProperty1

// One contrast rule of tokens/colours.json: every text on every surface.
internal class ContrastRule(val min: Double, val texts: List<KProperty1<TileworkColors, Color>>, val on: List<Surface>)

// `base`, or `percent` of `top` over it; without a `top` that is the text's own colour.
internal class Surface(
    val base: KProperty1<TileworkColors, Color>,
    val percent: Int = 0,
    val top: KProperty1<TileworkColors, Color>? = null
)

/**
 * A pair of colours that is hard to read: the ratio it [got] and the [min] it needs. [text] and [on] are names of
 * [TileworkColors]; [on] can be a wash, such as "ok 16% over surface".
 */
public data class LowContrast(
    /** The name of the text colour. */
    public val text: String,
    /** The name of the colour behind it, or a wash. */
    public val on: String,
    /** The contrast ratio of the two. */
    public val got: Double,
    /** The ratio they need. */
    public val min: Double
) {
    /** The pair and its ratio on one line. */
    override fun toString(): String = "$text on $on is $got, needs $min"
}

/** The contrast rules (WCAG) of the palettes; check your own colours with them in a test of your app. */
public object Contrast {
    /**
     * The pairs of [colors] below their minimum: empty when the colours are fine. Some pairs of [DarkColors] and
     * [LightColors] are too low themselves, such as muted text on a selected row; those are left out while both colours
     * are unchanged.
     */
    public fun check(colors: TileworkColors): List<LowContrast> = CONTRAST_RULES.flatMap { rule ->
        rule.texts.flatMap { text -> rule.on.mapNotNull { on -> low(colors, rule.min, text, on) } }
    }.distinct()

    private fun low(
        c: TileworkColors,
        min: Double,
        text: KProperty1<TileworkColors, Color>,
        on: Surface
    ): LowContrast? {
        val shown = shown(c, text, on)
        if (text.name in COPIED_COLOURS && SHIPPED.any { shown(it, text, on) == shown }) return null
        val got = ratio(shown.first, shown.second)
        if (got >= min) return null
        val name = if (on.percent == 0) on.base.name else "${(on.top ?: text).name} ${on.percent}% over ${on.base.name}"
        return LowContrast(text.name, name, floor(got * CENT) / CENT, min)
    }

    // The text and the surface as they show, see-through ones over what is under them.
    private fun shown(
        c: TileworkColors,
        text: KProperty1<TileworkColors, Color>,
        on: Surface
    ): Pair<List<Int>, List<Int>> {
        val base = blend(on.base.get(c), 1.0, bytes(c.surface))
        val under = if (on.percent == 0) base else blend((on.top ?: text).get(c), on.percent / CENT, base)
        return blend(text.get(c), 1.0, under) to under
    }

    // `top` at `amount` over the opaque `base`.
    private fun blend(top: Color, amount: Double, base: List<Int>): List<Int> {
        val a = amount * top.alpha
        return bytes(top).zip(base) { t, b -> (t * a + b * (1 - a)).roundToInt() }
    }

    private fun bytes(c: Color): List<Int> = c.toArgb().let {
        listOf(it shr 16 and BYTE, it shr 8 and BYTE, it and BYTE)
    }

    internal fun ratio(a: List<Int>, b: List<Int>): Double {
        val (x, y) = luminance(a) to luminance(b)
        return (maxOf(x, y) + 0.05) / (minOf(x, y) + 0.05)
    }

    private fun luminance(c: List<Int>): Double {
        val (r, g, b) = c.map {
            val x = it / BYTE.toDouble()
            if (x <= 0.04045) x / 12.92 else ((x + 0.055) / 1.055).pow(2.4)
        }
        return 0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    private val SHIPPED = listOf(DarkColors, LightColors)
    private const val CENT = 100.0
    private const val BYTE = 0xFF
}

package io.github.anshuman13.tilework

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.core.view.WindowCompat
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.ThemeColors
import io.github.anshuman13.tilework.colors.TileworkColors
import kotlin.math.roundToInt

private const val FONT_LIGHT = 300
private const val FONT_REGULAR = 400
private const val FONT_MEDIUM = 500
private const val FONT_SEMIBOLD = 600
private const val FONT_BOLD = 700

internal val LocalPalette = staticCompositionLocalOf { DarkColors }

/** The colours of the theme around this element, for what your app draws itself. */
public val palette: TileworkColors @Composable get() = LocalPalette.current

internal val LocalShape = staticCompositionLocalOf { TileworkShape() }

/** The shape of the theme around this element, for what your app draws itself. */
public val themeShape: TileworkShape @Composable get() = LocalShape.current

@OptIn(ExperimentalTextApi::class)
private fun variable(res: Int, vararg weights: Int) = FontFamily(
    weights.map {
        Font(res, FontWeight(it), variationSettings = FontVariation.Settings(FontVariation.weight(it)))
    }
)
internal val AppFont = variable(R.font.tilework_inter, FONT_LIGHT, FONT_REGULAR, FONT_MEDIUM, FONT_SEMIBOLD, FONT_BOLD)
internal val MonoFont = variable(R.font.tilework_jetbrains_mono, FONT_REGULAR, FONT_MEDIUM, FONT_BOLD)

// Made when it is first used: Type takes its font from this file, so it may be what starts it.
private val typography by lazy {
    Typography(
        displayLarge = Type.largeTitle, displayMedium = Type.display, displaySmall = Type.title,
        headlineLarge = Type.largeTitle, headlineMedium = Type.display, headlineSmall = Type.title,
        titleLarge = Type.title, titleMedium = Type.headline, titleSmall = Type.headline,
        bodyLarge = Type.body, bodyMedium = Type.meta, bodySmall = Type.caption,
        labelLarge = Type.callout, labelMedium = Type.label, labelSmall = Type.label,
    )
}

/** Which palette shows; [System] follows the phone's setting. */
public enum class ThemeMode { System, Light, Dark }

/**
 * What a user may set for long texts and code: [readingScale] makes the text under [readingDensity] larger or smaller,
 * [codeSize] is the size of code, and [codeWrap] wraps long code lines in place of scrolling them.
 */
@Immutable
public data class TextOptions(
    /** The size of long texts, as a factor. */
    public val readingScale: Float = 1f,
    /** The text size of code. */
    public val codeSize: TextUnit = Tokens.fsMd,
    /** Whether long lines of code wrap. */
    public val codeWrap: Boolean = false
)

internal val LocalTextOptions = staticCompositionLocalOf { TextOptions() }

/**
 * Wrap the whole app in this once; every component reads its colours, shape and words from it.
 *
 * @param dark The colours of the dark theme.
 * @param light The colours of the light theme.
 * @param mode Which of the two shows.
 * @param strings The words that components show by themselves.
 * @param text What people may set for long texts and code.
 * @param shape The sizes, corners and looks of the parts.
 * @param content The whole app.
 * @sample io.github.anshuman13.tilework.samples.TileworkThemeSample
 */
@Composable
public fun TileworkTheme(
    dark: TileworkColors = DarkColors,
    light: TileworkColors = LightColors,
    mode: ThemeMode = ThemeMode.System,
    strings: Strings = Strings(),
    text: TextOptions = TextOptions(),
    shape: TileworkShape = TileworkShape(),
    content: @Composable () -> Unit
) {
    val isDark = when (mode) {
        ThemeMode.System -> isSystemInDarkTheme()
        ThemeMode.Light -> false
        ThemeMode.Dark -> true
    }
    val c = if (isDark) dark else light
    val base = if (isDark) darkColorScheme() else lightColorScheme()
    val scheme = base.copy(
        primary = c.primary, onPrimary = c.onPrimary,
        primaryContainer = c.primaryContainer, onPrimaryContainer = c.onPrimaryContainer,
        secondary = c.fgMuted, onSecondary = c.bg,
        secondaryContainer = c.accentSoft, onSecondaryContainer = c.onSecondaryContainer,
        tertiary = c.hueSky, onTertiary = c.onPrimary,
        tertiaryContainer = c.infoContainer, onTertiaryContainer = c.onInfoContainer,
        error = c.err, onError = c.surface, errorContainer = c.errContainer, onErrorContainer = c.onErrContainer,
        background = c.bg, onBackground = c.fg, surface = c.bg, onSurface = c.fg,
        surfaceVariant = c.sunken, onSurfaceVariant = c.fgMuted,
        surfaceContainerLowest = c.containerLowest, surfaceContainerLow = c.containerLow, surfaceContainer = c.surface,
        surfaceContainerHigh = c.raised, surfaceContainerHighest = c.sunken,
        surfaceBright = c.raised, surfaceDim = c.bg,
        inverseSurface = c.inverseSurface, inverseOnSurface = c.inverseOnSurface, inversePrimary = c.inversePrimary,
        outline = c.borderStrong, outlineVariant = c.border, scrim = c.scrim, surfaceTint = Color.Transparent,
    )
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = view.context.activity()?.window ?: return@SideEffect
            WindowCompat.getInsetsController(window, view).run {
                isAppearanceLightStatusBars = !isDark
                isAppearanceLightNavigationBars = !isDark
            }
        }
    }
    val selection = TextSelectionColors(handleColor = c.accent, backgroundColor = c.accentSoft)
    CompositionLocalProvider(
        LocalPalette provides c,
        LocalShape provides shape,
        LocalContentColor provides c.fg,
        LocalStrings provides strings,
        LocalTextOptions provides text,
        LocalTextSelectionColors provides selection
    ) {
        MaterialTheme(colorScheme = scheme, typography = typography, content = content)
    }
}

/**
 * The same with one of the ready themes, such as `Themes.Blue`, or one you made with `Themes.of`.
 *
 * @param theme The colours in light and dark, and the shape.
 * @param mode Which of the two shows.
 * @param strings The words that components show by themselves.
 * @param text What people may set for long texts and code.
 * @param shape The sizes, corners and looks of the parts; that of the theme when you leave it out.
 * @param content The whole app.
 * @sample io.github.anshuman13.tilework.samples.ThemesSample
 */
@Composable
public fun TileworkTheme(
    theme: ThemeColors,
    mode: ThemeMode = ThemeMode.System,
    strings: Strings = Strings(),
    text: TextOptions = TextOptions(),
    shape: TileworkShape = theme.shape,
    content: @Composable () -> Unit
) {
    TileworkTheme(theme.dark, theme.light, mode, strings, text, shape, content)
}

private tailrec fun Context.activity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.activity()
    else -> null
}

// Android's font scale is a curve (large text grows less), so this scales the curve's result instead of
// passing a bigger font scale to a plain Density, which would lose the curve.
internal data class ScaledDensity(private val base: Density, private val scale: Float) : Density by base {
    override val fontScale get() = base.fontScale * scale
    override fun TextUnit.toDp(): Dp = with(base) { toDp() } * scale
    override fun TextUnit.toPx(): Float = with(base) { toPx() } * scale
    override fun TextUnit.roundToPx(): Int = toPx().roundToInt()
    override fun Dp.toSp(): TextUnit = with(base) { (this@toSp / scale).toSp() }
    override fun Float.toSp(): TextUnit = with(base) { (this@toSp / scale).toSp() }
    override fun Int.toSp(): TextUnit = toFloat().toSp()
}

/**
 * Provide this as `LocalDensity` around a long text, so it follows [TextOptions.readingScale] on top of Android's own
 * font size; icons and spacing stay as they are.
 */
@Composable
public fun readingDensity(): Density {
    val base = LocalDensity.current
    val scale = LocalTextOptions.current.readingScale
    return remember(base, scale) { if (scale == 1f) base else ScaledDensity(base, scale) }
}

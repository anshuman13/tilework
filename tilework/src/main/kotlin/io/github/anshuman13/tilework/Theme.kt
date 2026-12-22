package io.github.anshuman13.tilework

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.core.view.WindowCompat
import io.github.anshuman13.tilework.colors.AvColors
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors

private const val FONT_LIGHT = 300
private const val FONT_REGULAR = 400
private const val FONT_MEDIUM = 500
private const val FONT_SEMIBOLD = 600
private const val FONT_BOLD = 700

internal val LocalAv = staticCompositionLocalOf { DarkColors }

/** The colours of the theme around this element, for what your app draws itself. */
public val av: AvColors @Composable get() = LocalAv.current

@OptIn(ExperimentalTextApi::class)
private fun variable(res: Int, vararg weights: Int) = FontFamily(
    weights.map {
        Font(res, FontWeight(it), variationSettings = FontVariation.Settings(FontVariation.weight(it)))
    }
)
internal val AppFont = variable(R.font.tilework_inter, FONT_LIGHT, FONT_REGULAR, FONT_MEDIUM, FONT_SEMIBOLD, FONT_BOLD)
internal val MonoFont = variable(R.font.tilework_jetbrains_mono, FONT_REGULAR, FONT_MEDIUM, FONT_BOLD)

private val typography = Typography(
    displayLarge = Type.largeTitle, displayMedium = Type.display, displaySmall = Type.title,
    headlineLarge = Type.largeTitle, headlineMedium = Type.display, headlineSmall = Type.title,
    titleLarge = Type.title, titleMedium = Type.headline, titleSmall = Type.headline,
    bodyLarge = Type.body, bodyMedium = Type.meta, bodySmall = Type.caption,
    labelLarge = Type.callout, labelMedium = Type.label, labelSmall = Type.label,
)

/** Which palette shows; [System] follows the phone's setting. */
public enum class ThemeMode { System, Light, Dark }

/** Wrap the whole app in this once; every component reads its colours and words from it. */
@Composable
public fun TileworkTheme(
    dark: AvColors = DarkColors,
    light: AvColors = LightColors,
    mode: ThemeMode = ThemeMode.System,
    strings: Strings = Strings(),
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
        primary = c.accent, onPrimary = c.onPrimary,
        primaryContainer = c.primaryContainer, onPrimaryContainer = c.onPrimaryContainer,
        secondary = c.fgMuted, onSecondary = c.bg,
        secondaryContainer = c.accentSoft, onSecondaryContainer = c.onSecondaryContainer,
        tertiary = c.hueSky, onTertiary = c.onPrimary,
        tertiaryContainer = c.infoContainer, onTertiaryContainer = c.onInfoContainer,
        error = c.err, onError = c.onErr, errorContainer = c.errContainer, onErrorContainer = c.onErrContainer,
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
        LocalAv provides c,
        LocalStrings provides strings,
        LocalTextSelectionColors provides selection
    ) {
        MaterialTheme(colorScheme = scheme, typography = typography, content = content)
    }
}

private tailrec fun Context.activity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.activity()
    else -> null
}

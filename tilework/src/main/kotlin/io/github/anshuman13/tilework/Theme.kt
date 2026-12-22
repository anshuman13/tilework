package io.github.anshuman13.tilework

import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight

private const val FONT_LIGHT = 300
private const val FONT_REGULAR = 400
private const val FONT_MEDIUM = 500
private const val FONT_SEMIBOLD = 600
private const val FONT_BOLD = 700

@OptIn(ExperimentalTextApi::class)
private fun variable(res: Int, vararg weights: Int) = FontFamily(
    weights.map {
        Font(res, FontWeight(it), variationSettings = FontVariation.Settings(FontVariation.weight(it)))
    }
)
internal val AppFont = variable(R.font.tilework_inter, FONT_LIGHT, FONT_REGULAR, FONT_MEDIUM, FONT_SEMIBOLD, FONT_BOLD)
internal val MonoFont = variable(R.font.tilework_jetbrains_mono, FONT_REGULAR, FONT_MEDIUM, FONT_BOLD)

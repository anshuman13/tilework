package io.github.anshuman13.tilework

import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier

// True inside a sheet that already pads its content, so a row in it adds no side margin of its own.
internal val LocalSheetPadded = staticCompositionLocalOf { false }

// True at the end of a list row. There a 48dp icon box reaches 8dp into the row's 16dp end margin, so every trailing
// glyph sits on one line.
internal val LocalRowEnd = staticCompositionLocalOf { false }

@Composable
internal fun rowEndShift(): Modifier = if (LocalRowEnd.current) Modifier.offset(x = Tokens.sp4) else Modifier

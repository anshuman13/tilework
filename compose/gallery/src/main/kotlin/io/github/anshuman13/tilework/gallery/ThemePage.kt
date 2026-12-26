package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.colors.ThemeColors
import io.github.anshuman13.tilework.colors.Themes
import io.github.anshuman13.tilework.palette

/** Light or dark and the ready themes; the page itself changes with each pick. */
@Composable
fun ThemePage(
    mode: ThemeMode,
    onMode: (ThemeMode) -> Unit,
    theme: ThemeColors,
    onTheme: (ThemeColors) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier
) = Column(modifier) {
    PageHeader("Theme", onBack = onBack)
    SegmentedControl(
        ThemeMode.entries.map { Choice(it.name, it.name) },
        mode.name,
        { onMode(ThemeMode.valueOf(it)) },
        Modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp8)
    )
    // Large text gets fewer columns, so a name stays on one line.
    val column = Tokens.swipeAt * LocalDensity.current.fontScale
    LazyVerticalGrid(
        GridCells.Adaptive(column),
        Modifier.weight(1f).selectableGroup(),
        contentPadding = PaddingValues(horizontal = Tokens.listPad, vertical = Tokens.sp8),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalArrangement = Arrangement.spacedBy(Tokens.sp6)
    ) { items(Themes.all, { it.id }) { ThemeChoice(it, it.id == theme.id) { onTheme(it) } } }
}

@Composable
private fun ThemeChoice(theme: ThemeColors, on: Boolean, onClick: () -> Unit) = Column(
    Modifier.clip(RoundedCornerShape(Tokens.radiusLg)).selectable(on, role = Role.RadioButton, onClick = onClick)
        .padding(vertical = Tokens.sp4),
    horizontalAlignment = Alignment.CenterHorizontally,
    verticalArrangement = Arrangement.spacedBy(Tokens.sp4)
) {
    Canvas(
        Modifier.border(Tokens.strokeBold, if (on) palette.fg else Color.Transparent, CircleShape)
            .padding(Tokens.strokeBold + Tokens.sp2).size(Tokens.sp24)
    ) {
        drawArc(theme.light.accent, startAngle = 90f, sweepAngle = 180f, useCenter = true)
        drawArc(theme.dark.accent, startAngle = 270f, sweepAngle = 180f, useCenter = true)
    }
    Text(theme.name, style = Type.callout, color = if (on) palette.fg else palette.fgMuted)
}

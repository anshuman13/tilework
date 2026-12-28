package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import kotlin.math.roundToInt

private const val TOP = -90f
private const val TURN = 360f

/**
 * One thing that is known of a row or a page, such as its project. In a [ListRow] it stands in `below` and only tells;
 * in a [PropPanel] a tap changes it.
 *
 * @param text What is known, or the name of the property while it has no value.
 * @param icon The name of an icon before the text.
 * @param tint The colour of the icon; null for the usual one.
 * @param done A ring in place of the icon, filled as far as this part of 1.
 * @param set False while the property has no value, which shows it muted.
 * @param onClick Opens the choice of another value; null for one that only tells.
 * @sample io.github.anshuman13.tilework.samples.PropChipSample
 */
@Composable
public fun PropChip(
    text: String,
    modifier: Modifier = Modifier,
    icon: String? = null,
    tint: Color? = null,
    done: Float? = null,
    set: Boolean = true,
    onClick: (() -> Unit)? = null
) {
    if (onClick == null) return PropFact(text, icon, tint, done, modifier)
    val look = themeShape.chip
    val c = palette
    val iconInk = tint ?: if (set) look.iconInk(c) else look.unsetIconInk(c)
    val shape = RoundedCornerShape(look.corner)
    val edge = look.line?.let { Modifier.border(Tokens.hairline, it(c), shape) } ?: Modifier
    Row(
        modifier.keepRoom(look.touch).heightIn(min = look.height).clip(shape).background(look.fill(c)).then(edge)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(start = look.padStart, end = look.padEnd).padding(vertical = look.padVertical),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(look.gap)
    ) {
        PropWords(text, if (set) look.ink(c) else look.unsetInk(c), icon, look.iconSize, iconInk, done)
    }
}

@Composable
private fun PropFact(text: String, icon: String?, tint: Color?, done: Float?, modifier: Modifier = Modifier) {
    val look = themeShape.fact
    val c = palette
    val shape = RoundedCornerShape(look.corner)
    Row(
        modifier.heightIn(min = look.height).clip(shape).border(Tokens.hairline, look.line(c), shape)
            .padding(horizontal = Tokens.sp4, vertical = look.padVertical),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) { PropWords(text, c.fgMuted, icon, look.iconSize, tint ?: c.fgMuted, done) }
}

@Composable
private fun PropWords(text: String, ink: Color, icon: String?, iconSize: Dp, iconInk: Color, done: Float?) {
    if (done != null) DoneRing(done) else if (icon != null) TileworkIcon(icon, null, iconSize, tint = iconInk)
    Text(text, style = Type.callout, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
}

// Room for a finger around something that is drawn smaller, in the middle of it.
private fun Modifier.keepRoom(least: Dp) = layout { measurable, room ->
    val drawn = measurable.measure(room)
    val w = maxOf(drawn.width, least.roundToPx())
    val h = maxOf(drawn.height, least.roundToPx())
    layout(w, h) {
        drawn.place(((w - drawn.width) / 2f).roundToInt(), ((h - drawn.height) / 2f).roundToInt())
    }
}

/**
 * How far something is, as a small ring beside a count or a name.
 *
 * @param done The part that is done, of 1.
 * @sample io.github.anshuman13.tilework.samples.DoneRingSample
 */
@Composable
public fun DoneRing(done: Float, modifier: Modifier = Modifier) {
    val track = themeShape.ring.track(palette)
    val fill = themeShape.ring.fill(palette)
    Canvas(modifier.size(Tokens.stateIcon)) {
        val w = Tokens.strokeBold.toPx()
        val box = Size(size.width - w, size.height - w)
        val at = Offset(w / 2, w / 2)
        drawArc(track, TOP, TURN, false, at, box, style = Stroke(w))
        drawArc(fill, TOP, TURN * done.coerceIn(0f, 1f), false, at, box, style = Stroke(w))
    }
}

/**
 * What is known of the one thing a page shows, under its title: [PropChip]s that a tap changes, also those without a
 * value yet.
 *
 * @param onAdd Adds a button at the end for the properties that do not show.
 * @param content The [PropChip]s, the most important first.
 * @sample io.github.anshuman13.tilework.samples.PropPanelSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun PropPanel(
    modifier: Modifier = Modifier,
    onAdd: (() -> Unit)? = null,
    content: @Composable RowScope.() -> Unit
) {
    val look = themeShape.panel
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(look.corner)).background(look.fill(palette))
            .padding(horizontal = Tokens.sp4, vertical = look.padVertical),
        verticalAlignment = Alignment.Top
    ) {
        FlowRow(
            Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp3),
            itemVerticalAlignment = Alignment.CenterVertically,
            content = content
        )
        if (onAdd != null) AddProp(look, onAdd)
    }
}

@Composable
private fun AddProp(look: PropPanelShape, onClick: () -> Unit) {
    val name = LocalStrings.current.addProperty
    val fill = look.addFill ?: return IconBtn("add", name, onClick, iconSize = look.addIconSize)
    val chip = themeShape.chip
    // The mark stands at the end of what takes the tap.
    Box(
        Modifier.size(Tokens.touch, chip.touch).clip(CircleShape)
            .clickable(enabled = !resting, onClickLabel = name, role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.CenterEnd
    ) {
        Box(
            Modifier.size(chip.height).clip(RoundedCornerShape(chip.corner)).background(fill(palette)),
            contentAlignment = Alignment.Center
        ) { TileworkIcon("add", name, look.addIconSize, tint = palette.fgMuted) }
    }
}

package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow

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
    val shape = RoundedCornerShape(Tokens.radiusPill)
    val ink = if (onClick != null && set) palette.fg else palette.fgMuted
    val look = if (onClick == null) {
        Modifier.border(Tokens.hairline, palette.border, shape).padding(horizontal = Tokens.sp4, vertical = Tokens.sp1)
    } else {
        Modifier.background(palette.fill).clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = Tokens.sp5, vertical = Tokens.sp2)
    }
    Row(
        (if (onClick == null) modifier else modifier.minimumInteractiveComponentSize())
            .heightIn(min = if (onClick == null) Tokens.sizeXl else Tokens.size2xl).clip(shape).then(look),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) {
        if (done != null) {
            Ring(done)
        } else if (icon != null) {
            TileworkIcon(icon, null, Tokens.iconSm, tint = tint ?: palette.fgMuted)
        }
        Text(text, style = Type.callout, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun Ring(done: Float) {
    val track = palette.borderStrong
    val fill = palette.accent
    Canvas(Modifier.size(Tokens.stateIcon)) {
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
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(Tokens.radiusSheet)).background(palette.surface)
            .padding(horizontal = Tokens.sp4, vertical = Tokens.sp1),
        verticalAlignment = Alignment.Top
    ) {
        FlowRow(
            Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp3),
            itemVerticalAlignment = Alignment.CenterVertically,
            content = content
        )
        if (onAdd != null) IconBtn("add", LocalStrings.current.addProperty, onAdd, iconSize = Tokens.icon)
    }
}

package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.center
import androidx.compose.ui.unit.toOffset
import kotlin.math.roundToInt

private const val FAINT = 0.4f
private const val FADE_FROM = 0.6f

/**
 * An icon in a round button that lies on the page, such as Back in a [FloatingHeader].
 *
 * @param icon The name of the icon.
 * @param label What it does. TalkBack reads it.
 * @param onClick Runs after a tap.
 * @param enabled Off when false.
 * @param filled A stronger ground without a line, for a button in a dialog or sheet.
 * @sample io.github.anshuman13.tilework.samples.RoundBtnSample
 */
@Composable
public fun RoundBtn(
    icon: String,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    filled: Boolean = false
) {
    val look = if (filled) {
        Modifier.background(palette.fill)
    } else {
        Modifier.background(palette.surface).border(Tokens.hairline, palette.borderCard, CircleShape)
    }
    Box(
        modifier.size(Tokens.buttonMd).requiredSize(Tokens.touch).roundPress(label, enabled, onClick),
        contentAlignment = Alignment.Center
    ) {
        Box(Modifier.size(Tokens.buttonMd).clip(CircleShape).then(look), contentAlignment = Alignment.Center) {
            TileworkIcon(icon, label, Tokens.iconMd, Modifier.alpha(if (enabled) 1f else FAINT), palette.fgStrong)
        }
    }
}

// It takes the taps of 48dp, and shows them on what is drawn.
@Composable
private fun Modifier.roundPress(label: String, enabled: Boolean, onClick: () -> Unit) = clickable(
    interactionSource = remember { MutableInteractionSource() },
    indication = ripple(bounded = false, radius = Tokens.buttonMd / 2),
    enabled = enabled && !resting,
    onClickLabel = label,
    role = Role.Button,
    onClick = onClick
)

/**
 * The buttons over a page that scrolls under them: Back in a round button, the actions together in a pill, and between
 * them a small title once the large one of the page is out of sight. Give the page a title of its own, and lay a
 * [HeaderFade] over its top. For a page with a plain title use [PageHeader].
 *
 * @param onBack Shows Back.
 * @param onMenu Shows the button of the side list in place of Back.
 * @param shown How far the small title shows, 0 to 1. It is read while drawing, so a scroll composes nothing again.
 * @param title The small title: an icon and a [Text], one line.
 * @param actions The [RoundAction]s, at most two.
 * @sample io.github.anshuman13.tilework.samples.FloatingHeaderSample
 */
@Composable
public fun FloatingHeader(
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    onMenu: (() -> Unit)? = null,
    shown: () -> Float = { 0f },
    title: (@Composable RowScope.() -> Unit)? = null,
    actions: (@Composable RowScope.() -> Unit)? = null
) {
    val s = LocalStrings.current
    // Out of sight it takes no taps either.
    val titled by remember(shown) { derivedStateOf { shown() > 0f } }
    Row(
        modifier.fillMaxWidth().background(palette.bg).padding(horizontal = Tokens.headPad, vertical = Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
    ) {
        if (onBack != null) {
            RoundBtn("back", s.back, onBack, Modifier.turned())
        } else if (onMenu != null) {
            RoundBtn("menu", s.menu, onMenu)
        }
        Row(
            Modifier.weight(1f).graphicsLayer { alpha = shown().coerceIn(0f, 1f) },
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
        ) { if (titled) title?.invoke(this) }
        if (actions != null) {
            ActionPill(actions)
        }
    }
}

// Where the pill lies, for the actions in it.
private class PillPlace {
    var at: LayoutCoordinates? = null
}

private val LocalPill = staticCompositionLocalOf<PillPlace?> { null }

@Composable
private fun ActionPill(actions: @Composable RowScope.() -> Unit) {
    val pill = remember { PillPlace() }
    CompositionLocalProvider(LocalPill provides pill) {
        Row(
            Modifier.background(palette.surface, CircleShape).border(Tokens.hairline, palette.borderCard, CircleShape)
                .onPlaced { pill.at = it },
            content = actions
        )
    }
}

/**
 * One action in the pill of a [FloatingHeader].
 *
 * @param icon The name of the icon.
 * @param label What it does. TalkBack reads it.
 * @param onClick Runs after a tap.
 * @sample io.github.anshuman13.tilework.samples.FloatingHeaderSample
 */
@Composable
public fun RoundAction(icon: String, label: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val pill = LocalPill.current
    // What takes the tap is wider than what is drawn. It moves outwards, over the edge of the pill, so the next
    // action has as much.
    var outwards by remember { mutableFloatStateOf(0f) }
    Box(
        modifier.size(Tokens.buttonMd).onPlaced { me ->
            val row = pill?.at ?: return@onPlaced
            val middle = row.localPositionOf(me, me.size.center.toOffset()).x
            outwards = (middle - row.size.width / 2f) * (Tokens.touch / Tokens.buttonMd - 1)
        },
        contentAlignment = Alignment.Center
    ) {
        TileworkIcon(icon, null, Tokens.iconMd, tint = palette.fgStrong)
        Box(
            Modifier.absoluteOffset { IntOffset(outwards.roundToInt(), 0) }.requiredSize(Tokens.touch)
                .roundPress(label, true, onClick).semantics { contentDescription = label }
        )
    }
}

/**
 * The top of a page that fades under its [FloatingHeader]. Put it over the list, in the same `Box`.
 *
 * @param shown How strong it is, 0 to 1; the same as that of the header.
 * @sample io.github.anshuman13.tilework.samples.HeaderFadeSample
 */
@Composable
public fun HeaderFade(shown: () -> Float, modifier: Modifier = Modifier) {
    val page = palette.bg
    Box(
        modifier.fillMaxWidth().height(Tokens.rowOne).graphicsLayer { alpha = shown().coerceIn(0f, 1f) }
            .background(Brush.verticalGradient(FADE_FROM to page, 1f to page.copy(alpha = 0f)))
    )
}

/**
 * Rows that belong together in a sheet with round corners.
 *
 * @param content The [RoundRow]s.
 * @sample io.github.anshuman13.tilework.samples.RoundCardSample
 */
@Composable
public fun RoundCard(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit): Unit = Column(
    modifier.fillMaxWidth().padding(horizontal = Tokens.listPad).padding(bottom = Tokens.sp8)
        .clip(RoundedCornerShape(Tokens.radiusRound)).background(palette.groupCard),
    content = content
)

/**
 * A row of a [RoundCard]: a name with its value, which a tap changes. With [onToggle] it is a switch.
 *
 * @param label What it sets.
 * @param value The value it has now.
 * @param icon The name of an icon before the label.
 * @param tint The colour of the icon; null for the usual one.
 * @param line Parts it from the row above; false for the first one.
 * @param on Whether the switch is on.
 * @param onToggle Turns the row into a switch.
 * @param onClick Opens the values, such as a [Menu].
 * @param end What stands at the end in place of a value.
 * @sample io.github.anshuman13.tilework.samples.RoundCardSample
 */
@Composable
public fun RoundRow(
    label: String,
    modifier: Modifier = Modifier,
    value: String? = null,
    icon: String? = null,
    tint: Color? = null,
    line: Boolean = true,
    on: Boolean = false,
    onToggle: ((Boolean) -> Unit)? = null,
    onClick: (() -> Unit)? = null,
    end: (@Composable RowScope.() -> Unit)? = null
) {
    val press = when {
        onToggle != null -> Modifier.toggleable(on, role = Role.Switch, onValueChange = onToggle)
        onClick != null -> Modifier.clickable(role = Role.Button, onClick = onClick)
        else -> Modifier
    }
    Column(modifier.fillMaxWidth()) {
        if (line) Hairline()
        Row(
            press.fillMaxWidth().heightIn(min = Tokens.roundRow).padding(horizontal = Tokens.listPad),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
        ) {
            if (icon != null) TileworkIcon(icon, null, Tokens.icon, tint = tint ?: palette.fgMuted)
            Text(label, Modifier.weight(1f), style = Type.body.copy(fontWeight = FontWeight.Medium))
            if (value != null) {
                Text(value, style = Type.body)
                TileworkIcon("up-down", null, Tokens.arc, tint = palette.fgQuiet)
            }
            if (onToggle != null) SwitchMark(on)
            end?.invoke(this)
        }
    }
}

/**
 * Something that shows or does not, such as a property of the rows of a list. Put several side by side.
 *
 * @param text What it is.
 * @param on Whether it shows.
 * @param onChange Gets whether it shows now.
 * @sample io.github.anshuman13.tilework.samples.RoundChipSample
 */
@Composable
public fun RoundChip(text: String, on: Boolean, onChange: (Boolean) -> Unit, modifier: Modifier = Modifier) {
    val ground = if (on) Modifier.background(palette.fill) else Modifier
    Row(
        modifier.heightIn(min = Tokens.roundChip).clip(CircleShape).then(ground)
            .border(Tokens.hairline, if (on) palette.borderStrong.copy(alpha = FAINT) else palette.fill, CircleShape)
            .toggleable(on, role = Role.Checkbox, onValueChange = onChange)
            .padding(horizontal = Tokens.sp8 + Tokens.gapXs),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(text, style = Type.callout, color = palette.fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.colors.TileworkColors

private const val DISABLED_ALPHA = 0.38f
private const val OUTLINE_ALPHA = 0.2f

// Line icons are drawn on a 24 unit grid with most ink inside 3 to 21. Drawing the middle 22 units across the box gives
// them the same visible size as a codicon glyph of the same box size.
private const val ICON_VIEW = 22f
private const val ICON_INSET = 1f
private const val DASH_STROKES = 3

/**
 * How strong a button looks; one [Filled] on a screen, [Raised] on a card or a filled box, [Danger] for an action that
 * deletes, [Plain] for only its text.
 */
public enum class ButtonVariant { Filled, Outlined, Raised, Danger, Plain }

/**
 * How large a button is; [Lg] for the one action at the bottom of a page, and [Slim], as high as [Md] with a smaller
 * text, for three in a card.
 */
public enum class ButtonSize { Sm, Slim, Md, Lg }

/**
 * An action with its name on it; use [IconBtn] when only an icon fits.
 *
 * @param text The verb, such as "Save". It wraps when it does not fit.
 * @param variant How strong it looks.
 * @param size How large it is; every size can be tapped on 48dp.
 * @param icon The name of an icon before the text.
 * @param fill Takes the full width.
 * @param opens Shows an arrow down after the text, for a button that says what is chosen and opens the choices.
 * @sample io.github.anshuman13.tilework.samples.ButtonSample
 */
@Composable
public fun Button(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: ButtonVariant = ButtonVariant.Outlined,
    size: ButtonSize = ButtonSize.Md,
    icon: String? = null,
    enabled: Boolean = true,
    fill: Boolean = false,
    opens: Boolean = false,
) {
    val c = palette
    val on = enabled && !resting
    val (bg, fg) = variant.colours(c)
    val (h, pad, style) = size.measures()
    val gap = if (size == ButtonSize.Sm) Tokens.sp2 else Tokens.sp4
    val shape = RoundedCornerShape(Tokens.radiusPill)
    Row(
        modifier.minimumInteractiveComponentSize().then(
            if (fill) Modifier.fillMaxWidth() else Modifier
        ).heightIn(min = h).alpha(if (on) 1f else DISABLED_ALPHA).clip(shape).background(bg)
            .then(outline(variant, shape))
            .clickable(enabled = on, role = Role.Button, onClick = onClick)
            .padding(horizontal = pad, vertical = Tokens.sp2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(gap, Alignment.CenterHorizontally),
    ) {
        if (icon != null) TileworkIcon(icon, null, Tokens.iconSm, tint = fg)
        Text(text, Modifier.weight(1f, fill = false), style = style, color = fg, textAlign = TextAlign.Center)
        if (opens) TileworkIcon("chevron-down", null, Tokens.iconSm, tint = fg)
    }
}

private fun ButtonVariant.colours(c: TileworkColors) = when (this) {
    ButtonVariant.Filled -> c.primary to c.onPrimary
    ButtonVariant.Raised -> c.raised to c.fg
    ButtonVariant.Outlined, ButtonVariant.Plain -> Color.Transparent to c.fg
    ButtonVariant.Danger -> Color.Transparent to c.err
}

// The least height, the space at the sides and the text.
private fun ButtonSize.measures() = when (this) {
    ButtonSize.Sm -> Triple(Tokens.controlSm, Tokens.sp8, Type.callout)
    ButtonSize.Slim -> Triple(Tokens.buttonMd, Tokens.sp4, Type.callout)
    ButtonSize.Md -> Triple(Tokens.buttonMd, Tokens.sp8, Type.body.copy(fontWeight = FontWeight.Medium))
    ButtonSize.Lg -> Triple(Tokens.buttonLg, Tokens.sp12, Type.body.copy(fontWeight = FontWeight.SemiBold))
}

@Composable
private fun outline(variant: ButtonVariant, shape: Shape): Modifier = when (variant) {
    ButtonVariant.Filled, ButtonVariant.Plain -> Modifier
    ButtonVariant.Raised -> Modifier.border(Tokens.hairline, palette.borderCard, shape)
    else -> Modifier.border(Tokens.hairline, palette.fg.copy(alpha = OUTLINE_ALPHA), shape)
}

// Drawn at a fixed size that ignores the font scale.
/**
 * An icon by its codicon name, or one of our own marks, such as `mark-done` or `hexagon-half`; give [desc] only when no
 * text beside it says the same.
 *
 * @param name The name of the icon; an unknown one draws nothing.
 * @param desc What TalkBack reads; null when text beside it says the same.
 * @param size The width and height. It does not grow with the text size.
 * @param tint The colour.
 * @sample io.github.anshuman13.tilework.samples.TileworkIconSample
 */
@Composable
public fun TileworkIcon(
    name: String,
    desc: String? = null,
    size: Dp = Tokens.icon,
    modifier: Modifier = Modifier,
    tint: Color = LocalContentColor.current
) {
    Codicons.lines[name]?.let { (d, solid) -> return LineIcon(d, solid, desc, size, modifier, tint) }
    val code = Codicons.codepoints[name] ?: return
    val px = with(LocalDensity.current) { size.toSp() }
    Box(
        modifier.size(
            size
        ).then(
            if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier.clearAndSetSemantics {}
        ),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            String(Character.toChars(code)),
            style = TextStyle(fontFamily = CodiconFont, fontSize = px, lineHeight = px, color = tint),
            maxLines = 1,
            softWrap = false
        )
    }
}

private const val FULL = 100
private const val QUARTER_TO = 37
private const val HALF_TO = 62

/** The name of the hexagon icon that shows how far a project is, 0 to 100; only 100 is done. */
public fun hexagonOf(percent: Int): String = when {
    percent <= 0 -> "hexagon"
    percent <= QUARTER_TO -> "hexagon-quarter"
    percent <= HALF_TO -> "hexagon-half"
    percent < FULL -> "hexagon-most"
    else -> "hexagon-done"
}

// For an arrow that points on or back: it turns around in a language that reads from right to left.
@Composable
internal fun Modifier.turned(): Modifier =
    if (LocalLayoutDirection.current == LayoutDirection.Rtl) scale(-1f, 1f) else this

private val CodiconFont = FontFamily(Font(R.font.tilework_codicon))

// A thin outline glyph: path data in a 24 x 24 box, stroked with Tokens.stroke, and what is filled.
@Composable
private fun LineIcon(d: String?, solid: String?, desc: String?, size: Dp, modifier: Modifier, tint: Color) {
    val (line, fill) = remember(d, solid) { listOf(d, solid).map { it?.let(::parsed) } }
    val stroke = with(LocalDensity.current) { Tokens.stroke.toPx() }
    Canvas(
        modifier.size(
            size
        ).then(if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier.clearAndSetSemantics {})
    ) {
        val k = this.size.minDimension / ICON_VIEW
        scale(k, pivot = Offset.Zero) {
            translate(-ICON_INSET, -ICON_INSET) {
                fill?.let { drawPath(it, tint) }
                line?.let {
                    drawPath(
                        it,
                        tint,
                        style = Stroke(width = stroke / k, cap = StrokeCap.Round, join = StrokeJoin.Round)
                    )
                }
            }
        }
    }
}

// Where two parts overlap there is a hole.
private fun parsed(d: String) = PathParser().parsePathString(d).toPath().apply { fillType = PathFillType.EvenOdd }

/**
 * Two or three buttons side by side over the width of the page; give each `Modifier.weight(1f)`. With a large text size
 * those that do not fit go below.
 *
 * @param content The buttons, the main one last.
 * @sample io.github.anshuman13.tilework.samples.ButtonRowSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun ButtonRow(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit): Unit = FlowRow(
    modifier.fillMaxWidth().padding(horizontal = if (LocalSheetPadded.current) 0.dp else Tokens.listPad),
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    itemVerticalAlignment = Alignment.CenterVertically
) { content() }

/**
 * Buttons side by side over the full width, each at least as wide as its text needs. When they do not fit on one line,
 * as with a large text size, each has a line of its own. [ButtonRow] makes them equally wide.
 *
 * @param content The buttons, the main one last.
 * @sample io.github.anshuman13.tilework.samples.ButtonsAcrossSample
 */
@Composable
public fun ButtonsAcross(modifier: Modifier = Modifier, content: @Composable () -> Unit): Unit =
    Layout(content, modifier.fillMaxWidth()) { buttons, limits ->
        val gap = Tokens.sp4.roundToPx()
        val wide = acrossWidths(buttons.map { it.maxIntrinsicWidth(limits.maxHeight) }, limits.maxWidth, gap)
        val placed = buttons.mapIndexed { i, b -> b.measure(Constraints.fixedWidth(wide?.get(i) ?: limits.maxWidth)) }
        val gaps = gap * (placed.size - 1).coerceAtLeast(0)
        val tallest = placed.maxOfOrNull { it.height } ?: 0
        layout(limits.maxWidth, if (wide != null) tallest else placed.sumOf { it.height } + gaps) {
            var at = 0
            placed.forEach {
                if (wide != null) it.placeRelative(at, 0) else it.placeRelative(0, at)
                at += gap + if (wide != null) it.width else it.height
            }
        }
    }

// How wide each is on a line of [room], or null when they do not fit. [need] is what each text takes.
internal fun acrossWidths(need: List<Int>, room: Int, gap: Int): List<Int>? {
    var left = room - gap * (need.size - 1)
    if (need.sum() > left) return null
    val out = need.toMutableList()
    // The widest takes what it needs first, and the others share the rest.
    need.indices.sortedByDescending { need[it] }.forEachIndexed { done, i ->
        out[i] = maxOf(need[i], left / (need.size - done))
        left -= out[i]
    }
    return out
}

/** TalkBack says that it is chosen; for what is not, it says nothing. */
internal fun Modifier.chosen(on: Boolean): Modifier = if (on) semantics { selected = true } else this

/**
 * An action shown as an icon; [label] is what TalkBack reads.
 *
 * @param icon The name of the icon.
 * @param label What it does. TalkBack reads it.
 * @param on Shows it as chosen.
 * @param tint The colour of the icon; null for the usual one.
 * @param iconSize The size of the icon; the touch area stays 48dp.
 * @sample io.github.anshuman13.tilework.samples.IconBtnSample
 */
@Composable
public fun IconBtn(
    icon: String,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    on: Boolean = false,
    enabled: Boolean = true,
    tint: Color? = null,
    iconSize: Dp = Tokens.iconLg
) {
    val live = enabled && !resting
    Box(
        modifier.then(rowEndShift()).size(
            Tokens.touch
        ).clickable(
            interactionSource = remember { MutableInteractionSource() },
            indication = ripple(bounded = false, radius = Tokens.controlMd / 2),
            enabled = live,
            onClickLabel = label,
            role = Role.Button,
            onClick = onClick
        ).chosen(on).alpha(if (live) 1f else DISABLED_ALPHA),
        contentAlignment = Alignment.Center,
    ) { TileworkIcon(icon, label, iconSize, tint = tint ?: if (on) palette.fg else palette.fgMuted) }
}

/** The dot at the start of a [Chip], to tell two kinds apart; [Default] has none. */
public enum class ChipTone { Default, Blue, Violet }

/**
 * A small choice or fact, such as a filter; put several in a [ChipRow]. [on] is the chosen one, [late] and [warn]
 * colour the text, and [quiet] gives the dashed outline of a value that is not set.
 *
 * @param onClick Runs after a tap; null for a fact that cannot be tapped.
 * @param on Shows it as chosen.
 * @param late Colours the text as something that is too late.
 * @param warn Colours the text as something that needs a look.
 * @param tone A dot before the text, to tell two kinds apart.
 * @param quiet A dashed outline, for a value that is not set.
 * @param icon The name of an icon before the text.
 * @param trailingIcon The name of an icon after the text.
 * @param trailingLabel What TalkBack reads for that icon.
 * @sample io.github.anshuman13.tilework.samples.ChipRowSample
 */
@Composable
public fun Chip(
    text: String,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
    on: Boolean = false,
    late: Boolean = false,
    warn: Boolean = false,
    tone: ChipTone = ChipTone.Default,
    quiet: Boolean = false,
    icon: String? = null,
    trailingIcon: String? = null,
    trailingLabel: String? = null,
) {
    val c = palette
    val fg = when {
        late -> c.err
        warn -> c.warn
        on -> c.accentText
        else -> c.fgMuted
    }
    val bg = if (on) c.accentSoft else Color.Transparent
    val dot = when (tone) { ChipTone.Blue -> c.hueBlue
        ChipTone.Violet -> c.hueViolet
        ChipTone.Default -> null }
    val shape = RoundedCornerShape(Tokens.radius)
    val outline = when {
        on -> Modifier.border(Tokens.hairline, c.accent, shape)
        quiet -> Modifier.dashedBorder(Tokens.hairline, c.fg.copy(alpha = OUTLINE_ALPHA), Tokens.radius)
        else -> Modifier.border(Tokens.hairline, c.border, shape)
    }
    Row(
        modifier.minimumInteractiveComponentSize().heightIn(
            min = Tokens.size2xl
        ).widthIn(min = Tokens.touch).clip(shape).background(bg).then(outline)
            .then(
                if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick).chosen(on) else Modifier
            ).padding(horizontal = Tokens.sp6, vertical = Tokens.sp1),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4, Alignment.CenterHorizontally),
    ) {
        if (dot != null) Box(Modifier.size(Tokens.dot).clip(CircleShape).background(dot))
        if (icon != null) TileworkIcon(icon, null, Tokens.iconSm, tint = fg)
        Text(text, style = Type.callout, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (trailingIcon != null) TileworkIcon(trailingIcon, trailingLabel, Tokens.iconSm, tint = fg)
    }
}

/**
 * A line of chips that scrolls sideways when they do not fit.
 *
 * @param content The chips.
 * @sample io.github.anshuman13.tilework.samples.ChipRowSample
 */
@Composable
public fun ChipRow(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) {
    val scroll = rememberScrollState()
    Row(
        modifier.fillMaxWidth().edgeFade(scroll).horizontalScroll(scroll).padding(
            horizontal = Tokens.listPad,
            vertical = Tokens.sp4
        ),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically,
        content = content
    )
}

/** A dashed outline, for a place that is still empty. */
public fun Modifier.dashedBorder(width: Dp, color: Color, radius: Dp): Modifier = drawBehind {
    val w = width.toPx()
    val r = radius.toPx()
    drawRoundRect(
        color,
        Offset(w / 2, w / 2),
        Size(size.width - w, size.height - w),
        CornerRadius(r, r),
        Stroke(w, pathEffect = PathEffect.dashPathEffect(floatArrayOf(w * DASH_STROKES, w * DASH_STROKES)))
    )
}

/**
 * The round button that floats over a list for its main action, such as adding; one on a page.
 *
 * @param icon The name of the icon.
 * @param label What it does. TalkBack reads it.
 * @sample io.github.anshuman13.tilework.samples.FabSample
 */
@Composable
public fun Fab(icon: String, label: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    androidx.compose.material3.Surface(
        onClick,
        modifier.size(Tokens.fab).semantics { role = Role.Button },
        shape = CircleShape,
        color = palette.primary,
        contentColor = palette.onPrimary,
        shadowElevation = Tokens.shadowMd
    ) {
        Box(contentAlignment = Alignment.Center) { TileworkIcon(icon, label, Tokens.iconXl) }
    }
}

/**
 * Makes a [ListRow] or [SettingsRow] a switch: the whole row toggles and TalkBack reads it as one item. When the row
 * has a tap of its own, only the switch toggles.
 */
public class Toggle(
    /** Whether the switch is on. */
    public val checked: Boolean,
    /** Whether it can be changed. */
    public val enabled: Boolean = true,
    /** Gets the new value after a tap. */
    public val onChange: (Boolean) -> Unit
)

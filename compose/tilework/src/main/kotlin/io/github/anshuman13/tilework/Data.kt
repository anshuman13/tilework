package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.VerticalDivider
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.colors.TileworkColors
import androidx.compose.material3.Text as M3Text

/** One tab of [Tabs]. */
public data class TabItem(
    /** What the callback gets when this is tapped. */
    public val id: String,
    /** The name that shows. */
    public val label: String,
    /** How many things it holds; shows after the name in a pill. */
    public val count: Int? = null
)

/**
 * Switches between views of one page; the row scrolls when the tabs do not fit.
 *
 * @param items The views, in the order they show.
 * @param selected The `id` of the view that shows.
 * @param onSelect Gets the `id` of the tab that was tapped.
 * @param plain Marks the chosen tab with heavier text only, without lines.
 * @param pills Marks it with a fill, and puts what does not fit on a second line, so every view is in sight.
 * @param filtered Whether a filter is on, which colours the button of [onFilter].
 * @param filters How many filters are on; shows after that button.
 * @param onFilter Puts a filter button in the chosen pill; open a [FilterSheet] here.
 * @sample io.github.anshuman13.tilework.samples.TabsSample
 */
@Composable
public fun Tabs(
    items: List<TabItem>,
    selected: String?,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    plain: Boolean = false,
    pills: Boolean = false,
    filtered: Boolean = false,
    filters: Int = 0,
    onFilter: (() -> Unit)? = null
) {
    if (pills) return PillTabs(items, selected, onSelect, FilterButton(filtered, filters, onFilter), modifier)
    val scroll = rememberScrollState()
    Column(modifier.fillMaxWidth()) {
        Row(
            Modifier.edgeFade(scroll).horizontalScroll(scroll).selectableGroup().padding(horizontal = Tokens.listPad),
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp8)
        ) { items.forEach { t -> OneTab(t, t.id == selected, plain) { onSelect(t.id) } } }
        if (!plain) HorizontalDivider(thickness = Tokens.hairline, color = palette.border)
    }
}

private const val DISABLED_ALPHA = 0.38f

private class FilterButton(val on: Boolean, val count: Int, val open: (() -> Unit)?)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PillTabs(
    items: List<TabItem>,
    selected: String?,
    onSelect: (String) -> Unit,
    filter: FilterButton,
    modifier: Modifier = Modifier
) {
    val look = themeShape.pills
    FlowRow(
        modifier.fillMaxWidth().selectableGroup().padding(horizontal = look.side),
        horizontalArrangement = Arrangement.spacedBy(look.gap),
        itemVerticalAlignment = Alignment.CenterVertically
    ) {
        items.forEach { t ->
            val on = t.id == selected
            PillTab(t, on, look, filter) { onSelect(t.id) }
        }
    }
}

// The fill is lower than what a finger can hit.
private fun Modifier.pill(fill: Color, line: Color?, height: Dp, corner: Dp) = drawBehind {
    val h = if (size.height > Tokens.touch.toPx()) size.height else height.toPx()
    val top = Offset(0f, (size.height - h) / 2)
    val (box, round) = Size(size.width, h) to CornerRadius(minOf(h / 2, corner.toPx()))
    drawRoundRect(fill, top, box, round)
    if (line != null) drawRoundRect(line, top, box, round, style = Stroke(Tokens.hairline.toPx()))
}

@Composable
private fun PillTab(tab: TabItem, on: Boolean, look: PillsShape, filter: FilterButton, onClick: () -> Unit) {
    val c = palette
    Row(
        if (on) Modifier.pill(look.fill(c), look.line?.invoke(c), look.height, look.corner) else Modifier,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            Modifier.heightIn(min = Tokens.touch).widthIn(min = look.minWidth).clip(RoundedCornerShape(look.corner))
                .selectable(on, role = Role.Tab, onClick = onClick).padding(horizontal = Tokens.sp6),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp3, Alignment.CenterHorizontally)
        ) {
            if (on) {
                PillWords(tab, Type.callout, look.chosenInk(c), look.countInk(c))
            } else {
                PillWords(tab, look.restStyle, c.fgMuted, c.fgMuted)
            }
        }
        if (on && filter.open != null) {
            val line = c.borderStrong
            VerticalDivider(
                Modifier.height(Tokens.icon),
                Tokens.hairline,
                line.copy(alpha = line.alpha * look.dividerAlpha)
            )
            FilterPart(filter, look, filter.open)
        }
    }
}

@Composable
private fun PillWords(tab: TabItem, style: TextStyle, ink: Color, countInk: Color) {
    M3Text(tab.label, style = style, color = ink, maxLines = 1)
    if (tab.count != null) M3Text("${tab.count}", style = style, color = countInk, maxLines = 1)
}

@Composable
private fun FilterPart(filter: FilterButton, look: PillsShape, onClick: () -> Unit) {
    val name = LocalStrings.current.filter
    Box(contentAlignment = Alignment.Center) {
        FilterMark(filter, look)
        Box(
            Modifier.matchParentSize().reach(look.gap).clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = ripple(bounded = false, radius = Tokens.controlMd / 2),
                enabled = !resting,
                onClickLabel = name,
                role = Role.Button,
                onClick = onClick
            ).chosen(filter.on).semantics {
                contentDescription = if (filter.count > 0) "$name ${filter.count}" else name
            }
        )
    }
}

@Composable
private fun FilterMark(filter: FilterButton, look: PillsShape) = Row(
    Modifier.heightIn(min = Tokens.touch).clearAndSetSemantics {}
        .alpha(if (resting) DISABLED_ALPHA else 1f).padding(horizontal = look.filterPad),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
) {
    val ink = look.filterInk(palette)
    val tint = if (filter.on && filter.count == 0) look.filterOnInk(palette) else ink
    TileworkIcon(look.filterIcon, null, look.filterIconSize, tint = tint)
    if (filter.count > 0) M3Text("${filter.count}", style = Type.callout, color = ink, maxLines = 1)
}

// Takes the taps of 48dp where less is drawn: first those of the free room [after] it, then those of what is before it.
private fun Modifier.reach(after: Dp) = layout { measurable, room ->
    val more = (Tokens.touch.roundToPx() - room.maxWidth).coerceAtLeast(0)
    val button = measurable.measure(Constraints.fixed(room.maxWidth + more, room.maxHeight))
    layout(room.maxWidth, room.maxHeight) {
        button.placeRelative(-(more - after.roundToPx()).coerceAtLeast(0), 0)
    }
}

@Composable
private fun OneTab(t: TabItem, on: Boolean, plain: Boolean, onClick: () -> Unit) {
    val c = palette
    val style = if (!plain) Type.subheadline else if (on) Type.headline else Type.body
    Column(
        Modifier.width(IntrinsicSize.Max).heightIn(min = Tokens.touch)
            .selectable(on, role = Role.Tab, onClick = onClick),
        verticalArrangement = Arrangement.Bottom
    ) {
        Box(Modifier.weight(1f, fill = false).padding(vertical = Tokens.sp6), contentAlignment = Alignment.Center) {
            M3Text(t.label, style = style, color = if (on) c.fg else c.fgMuted, maxLines = 1)
        }
        if (!plain) {
            Box(
                Modifier.fillMaxWidth().height(Tokens.strokeBold).clip(CircleShape)
                    .background(if (on) c.fg else c.bg.copy(alpha = 0f))
            )
        }
    }
}

/** Where the text of a [Table] column sits; [End] for numbers. */
public enum class ColumnAlign { Start, End, Center }

/** The header, share of the width and alignment of one [Table] column. */
public data class TableColumn(
    /** The name above the column. */
    public val header: String,
    /** The share of the width, compared with the other columns. */
    public val weight: Float = 1f,
    /** Where the text sits in the column. */
    public val align: ColumnAlign = ColumnAlign.Start
)

private fun ColumnAlign.text() = when (this) { ColumnAlign.Start -> TextAlign.Start
    ColumnAlign.End -> TextAlign.End
    ColumnAlign.Center -> TextAlign.Center }

/**
 * Short text in rows and columns; [empty] shows when there are no rows.
 *
 * @param columns The header, width and alignment of each column.
 * @param rows The cells of each row, in the order of [columns].
 * @param empty The text that shows when there are no rows.
 * @sample io.github.anshuman13.tilework.samples.TableSample
 */
@Composable
public fun Table(
    columns: List<TableColumn>,
    rows: List<List<String>>,
    modifier: Modifier = Modifier,
    empty: String? = null
) {
    val c = palette
    val heavy = Type.subheadline.copy(fontWeight = FontWeight.SemiBold)

    @Composable
    fun Line(cells: List<String>, style: TextStyle) = columns.forEachIndexed { i, col ->
        M3Text(cells.getOrElse(i) { "" }, style = style, color = c.fg, textAlign = col.align.text())
    }
    Column(modifier.fillMaxWidth()) {
        Layout({
            Line(columns.map { it.header }, heavy)
            rows.forEach { r ->
                HorizontalDivider(thickness = Tokens.hairline, color = c.border)
                Line(r, Type.subheadline)
            }
            if (rows.isEmpty()) HorizontalDivider(thickness = Tokens.hairline, color = c.border)
        }, measurePolicy = remember(columns) { TablePolicy(columns.map { it.weight }) })
        if (rows.isEmpty() && empty != null) {
            M3Text(
                empty,
                Modifier.fillMaxWidth().padding(vertical = Tokens.sp6),
                style = Type.subheadline,
                color = c.fgMuted,
                textAlign = TextAlign.Center
            )
        }
    }
}

// Lines of one cell for each column, with a divider after each line but the last.
private class TablePolicy(private val weights: List<Float>) : MeasurePolicy {
    override fun MeasureScope.measure(measurables: List<Measurable>, constraints: Constraints): MeasureResult {
        if (weights.isEmpty()) return layout(constraints.minWidth, constraints.minHeight) {}
        val gap = Tokens.sp6.roundToPx()
        val pad = Tokens.sp4.roundToPx()
        val lines = measurables.chunked(weights.size + 1)
        val least = weights.indices.map { i -> lines.maxOf { it.getOrNull(i)?.minIntrinsicWidth(Int.MAX_VALUE) ?: 0 } }
        val gaps = gap * (weights.size - 1)
        val wide = if (constraints.hasBoundedWidth) constraints.maxWidth else least.sum() + gaps
        val widths = shares(wide - gaps, weights, least)
        val cells = lines.map { line ->
            line.mapIndexed { i, cell -> cell.measure(Constraints.fixedWidth(widths.getOrElse(i) { wide })) }
        }
        val heights = cells.map { line -> line.take(widths.size).maxOf { it.height } + pad * 2 }
        val rules = cells.sumOf { it.getOrNull(widths.size)?.height ?: 0 }
        return layout(wide, heights.sum() + rules) {
            var y = 0
            cells.forEachIndexed { n, line ->
                var x = 0
                widths.forEachIndexed { i, w ->
                    line[i].placeRelative(x, y + pad)
                    x += w + gap
                }
                y += heights[n]
                line.getOrNull(widths.size)?.let {
                    it.placeRelative(0, y)
                    y += it.height
                }
            }
        }
    }
}

/** Splits [room] by [weights], but gives no column less than [least], its longest word, while there is room for all. */
internal fun shares(room: Int, weights: List<Float>, least: List<Int>): List<Int> {
    if (least.sum() >= room) return least.map { (it.toLong() * room / least.sum().coerceAtLeast(1)).toInt() }
    val fixed = mutableSetOf<Int>()
    while (true) {
        val free = weights.indices - fixed
        val left = room - fixed.sumOf { least[it] }
        val total = free.sumOf { weights[it].toDouble() }
        val short = free.filter { least[it] > left * weights[it] / total }
        if (short.isEmpty()) {
            return weights.indices.map { if (it in fixed) least[it] else (left * weights[it] / total).toInt() }
        }
        fixed += short
    }
}

/** The colour of a [Progress] bar; [Ok] for finished work. */
public enum class ProgressTone { Accent, Ok, Neutral }

internal fun ProgressTone.color(c: TileworkColors) = when (this) { ProgressTone.Accent -> c.primary
    ProgressTone.Ok -> c.ok
    ProgressTone.Neutral -> c.fgMuted }

internal fun progressFraction(
    value: Float,
    max: Float = 1f
): Float = if (max <= 0f) 0f else (value / max).coerceIn(0f, 1f)

/**
 * How far a task is, when the end is known; use [Spinner] when it is not.
 *
 * @param value How far it is, from 0 to [max].
 * @param max The value of a full bar.
 * @param small Draws a thinner bar.
 * @param tone The colour of the bar.
 * @sample io.github.anshuman13.tilework.samples.ProgressSample
 */
@Composable
public fun Progress(
    value: Float,
    modifier: Modifier = Modifier,
    max: Float = 1f,
    small: Boolean = false,
    tone: ProgressTone = ProgressTone.Accent
) {
    val m = modifier.fillMaxWidth().height(if (small) Tokens.strokeBold else Tokens.sp2).clip(CircleShape)
    val c = palette
    LinearProgressIndicator(
        { progressFraction(value, max) },
        m,
        color = tone.color(c),
        trackColor = c.hover,
        strokeCap = StrokeCap.Round,
        gapSize = 0.dp,
        drawStopIndicator = {}
    )
}

/**
 * A grey spinner for a short load. It draws every frame, so do not use it for long work.
 *
 * @sample io.github.anshuman13.tilework.samples.SpinnerSample
 */
@Composable
public fun Spinner(modifier: Modifier = Modifier): Unit =
    CircularProgressIndicator(
        modifier.size(Tokens.iconMd),
        color = palette.fgMuted,
        strokeWidth = Tokens.strokeBold
    )

/**
 * The end of a list that has more rows: a button, a spinner while [loading], or the [error] with a way to retry.
 *
 * @param onClick Runs after a tap on the button, also to try again.
 * @param loading Shows a spinner in place of the button.
 * @param error What went wrong, above a button to try again.
 * @sample io.github.anshuman13.tilework.samples.LoadMoreSample
 */
@Composable
public fun LoadMore(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    loading: Boolean = false,
    error: String? = null,
) {
    val s = LocalStrings.current
    Column(
        modifier.fillMaxWidth().heightIn(min = Tokens.rowOne).padding(horizontal = Tokens.listPad),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Tokens.sp4, Alignment.CenterVertically)
    ) {
        if (loading) {
            Spinner(Modifier.semantics { contentDescription = s.loading })
        } else {
            if (error != null) Text(error, style = Type.subheadline, color = palette.err, textAlign = TextAlign.Center)
            Button(if (error == null) s.loadMore else s.tryAgain, onClick)
        }
    }
}

/** How a change reads: a gain, a loss, none, or unknown. */
public enum class StatTone { Gain, Loss, Flat, None }

/** The colour of a change, for a number of your own. */
@Composable
public fun StatTone.color(): Color = color(palette)

/** A change as text with its sign, made by [statChange]. */
public data class StatChange(
    /** The change with its sign, such as "+3.2%". */
    public val text: String,
    /** How the change reads, which sets its colour. */
    public val tone: StatTone
)

private const val TENTHS_PER_UNIT = 1000.0
private const val TENTHS = 10

/** The change from [base] to [value] in percent, for a [StatTile]; empty when there is no base. */
public fun statChange(value: Double, base: Double?): StatChange {
    val b = base?.takeIf { it != 0.0 && it.isFinite() }
    val known = b != null && value.isFinite()
    val tenths = if (known) Math.round((value - b) * TENTHS_PER_UNIT / kotlin.math.abs(b)) else 0L
    val a = kotlin.math.abs(tenths)
    return when {
        !known -> StatChange("", StatTone.None)
        tenths == 0L -> StatChange("0.0%", StatTone.Flat)
        tenths > 0 -> StatChange("+${a / TENTHS}.${a % TENTHS}%", StatTone.Gain)
        else -> StatChange("-${a / TENTHS}.${a % TENTHS}%", StatTone.Loss)
    }
}

internal enum class MeterLevel { Ok, Near, Over }

internal data class MeterState(val fraction: Float, val level: MeterLevel)

internal const val METER_NEAR = 0.9
private const val PERCENT = 100

internal fun meterState(value: Double, limit: Double, near: Double = METER_NEAR): MeterState {
    if (!(limit > 0.0) || !value.isFinite()) return MeterState(0f, MeterLevel.Ok)
    val raw = value / limit
    val level = when {
        raw >= 1.0 -> MeterLevel.Over
        raw >= near -> MeterLevel.Near
        else -> MeterLevel.Ok
    }
    return MeterState(raw.coerceIn(0.0, 1.0).toFloat(), level)
}

// Over the limit it says so: 104% is not 100%.
internal fun meterPercent(value: Double, limit: Double): Long =
    if (limit > 0.0 && value.isFinite()) Math.round(value / limit * PERCENT).coerceAtLeast(0) else 0

internal fun StatTone.color(c: TileworkColors) = when (this) {
    StatTone.Gain -> c.gain
    StatTone.Loss -> c.loss
    StatTone.Flat, StatTone.None -> c.fgMuted
}

/**
 * One number with its label and the change that explains it; [tone] colours the number itself when it is a gain or
 * loss.
 *
 * @param label What the number counts.
 * @param value The number, as text with its unit.
 * @param change The change below it, from [statChange].
 * @param note A muted text beside the change.
 * @param tone Colours the number itself.
 * @sample io.github.anshuman13.tilework.samples.StatTileSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun StatTile(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
    change: StatChange? = null,
    note: String? = null,
    tone: StatTone? = null
) {
    val c = palette
    Column(modifier.semantics(mergeDescendants = true) {}, verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        Text(label, style = Type.caption, color = c.fgMuted)
        val valueColor = tone?.takeIf { it == StatTone.Gain || it == StatTone.Loss }?.color(c) ?: c.fg
        Text(value, style = Type.title.asValue(), color = valueColor)
        val text = change?.text.orEmpty()
        if (text.isNotEmpty() || note != null) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                if (text.isNotEmpty()) Text(text, style = Type.subheadline.asValue(), color = change!!.tone.color(c))
                if (note != null) Text(note, style = Type.subheadline, color = c.fgMuted)
            }
        }
    }
}

/**
 * A value against a limit; it turns to the warning colour at [near] and to the error colour at the limit.
 *
 * @param label What is measured.
 * @param value The value now.
 * @param limit The value of a full bar.
 * @param amount The text at the end; the percentage by default.
 * @param meta A muted line under the bar.
 * @param mark A value to mark on the bar, such as where it should be by now.
 * @param near The share of [limit] from which it warns.
 * @sample io.github.anshuman13.tilework.samples.MeterSample
 */
@Composable
public fun Meter(
    label: String,
    value: Double,
    modifier: Modifier = Modifier,
    limit: Double = 100.0,
    amount: String? = null,
    meta: String? = null,
    mark: Double? = null,
    near: Double = METER_NEAR
) {
    val c = palette
    val s = meterState(value, limit, near)
    val fill = when (s.level) {
        MeterLevel.Ok -> c.primary
        MeterLevel.Near -> c.warn
        MeterLevel.Over -> c.err
    }
    val shown = amount ?: "${meterPercent(value, limit)}%"
    Column(
        modifier.fillMaxWidth().semantics(mergeDescendants = true) {
            contentDescription = listOfNotNull("$label $shown", meta).joinToString()
        },
        verticalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) {
        NameAndValue(Modifier.fillMaxWidth()) {
            Text(label, style = Type.body, color = c.fg)
            Text(shown, style = Type.body.asValue(), color = c.fgMuted)
        }
        Box(
            Modifier.fillMaxWidth().height(if (mark == null) Tokens.sp4 else Tokens.sp6),
            contentAlignment = Alignment.CenterStart
        ) {
            Box(Modifier.fillMaxWidth().height(Tokens.sp2).clip(CircleShape).background(c.hover)) {
                Box(Modifier.fillMaxWidth(s.fraction).height(Tokens.sp2).clip(CircleShape).background(fill))
            }
            if (mark != null) {
                Row(Modifier.fillMaxWidth()) {
                    Box(Modifier.fillMaxWidth(meterState(mark, limit).fraction))
                    Box(Modifier.width(Tokens.strokeBold).height(Tokens.sp6).background(c.fg))
                }
            }
        }
        if (meta != null) Text(meta, style = Type.caption, color = c.fgMuted)
    }
}

/** The colour of a value in a [KeyValueList]. */
public enum class KeyValueTone { Gain, Loss, Muted }

/** One row of a [KeyValueList]. */
public data class KeyValueItem(
    /** The name of the fact, at the start of the row. */
    public val label: String,
    /** The fact, at the end of the row. */
    public val value: String,
    /** The colour of the value; null for the usual one. */
    public val tone: KeyValueTone? = null
)

/**
 * Facts about one thing, with the label at the start and the value at the end.
 *
 * @param items The facts, in the order they show.
 * @sample io.github.anshuman13.tilework.samples.KeyValueListSample
 */
@Composable
public fun KeyValueList(items: List<KeyValueItem>, modifier: Modifier = Modifier) {
    val c = palette
    Column(modifier.fillMaxWidth()) {
        items.forEach { item ->
            Layout(
                modifier = Modifier.fillMaxWidth().heightIn(min = Tokens.touch)
                    .padding(horizontal = Tokens.listPad, vertical = Tokens.sp6 + Tokens.sp1)
                    .semantics(mergeDescendants = true) {},
                measurePolicy = KeyValuePolicy,
                content = {
                    Text(
                        item.label,
                        style = Type.body,
                        color = c.fgMuted,
                    )
                    val color = when (item.tone) {
                        KeyValueTone.Gain -> c.gain
                        KeyValueTone.Loss -> c.loss
                        KeyValueTone.Muted -> c.fgMuted
                        null -> c.fg
                    }
                    val ltr = LocalLayoutDirection.current == LayoutDirection.Ltr
                    Text(
                        item.value,
                        style = Type.body.asValue(),
                        color = color,
                        textAlign = if (ltr) TextAlign.Right else TextAlign.Left
                    )
                }
            )
        }
    }
}

private const val VALUE_SHARE = 2f / 3

// A long value leaves a third of the row to the label, or more when its longest word needs it.
private val KeyValuePolicy = MeasurePolicy { (label, value), room ->
    val all = if (room.hasBoundedWidth) {
        room.maxWidth
    } else {
        label.maxIntrinsicWidth(Constraints.Infinity) * 2 + value.maxIntrinsicWidth(Constraints.Infinity) * 2
    }
    val wide = all - Tokens.sp6.roundToPx()
    val word = label.minIntrinsicWidth(Constraints.Infinity).coerceAtMost(wide / 2)
    val end = value.measure(Constraints(maxWidth = minOf((all * VALUE_SHARE).toInt(), wide - word)))
    val start = label.measure(Constraints(maxWidth = wide - end.width))
    val line = maxOf(start[FirstBaseline], end[FirstBaseline])
    val (startTop, endTop) = line - start[FirstBaseline] to line - end[FirstBaseline]
    val height = maxOf(startTop + start.height, endTop + end.height, room.minHeight)
    layout(all, height) {
        start.placeRelative(0, startTop)
        end.placeRelative(all - end.width, endTop)
    }
}

/**
 * One event in a list ordered by time; set [last] on the last row to end the line.
 *
 * @param time When it happened, such as "09:30".
 * @param title What happened.
 * @param meta A muted line under the title.
 * @param icon The name of an icon on the line; a dot without one.
 * @param last Ends the line, for the last row.
 * @param selected Shows the row as chosen.
 * @param onClick Runs after a tap; null when it opens nothing.
 * @sample io.github.anshuman13.tilework.samples.TimelineRowSample
 */
@Composable
public fun TimelineRow(
    time: String,
    title: String,
    modifier: Modifier = Modifier,
    meta: String? = null,
    icon: String? = null,
    last: Boolean = false,
    selected: Boolean = false,
    onClick: (() -> Unit)? = null
) {
    val c = palette
    val click = if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier
    Row(
        modifier.fillMaxWidth().height(IntrinsicSize.Min)
            .heightIn(min = if (meta == null) Tokens.rowOne else Tokens.rowTwo)
            .background(if (selected) c.selected else Color.Transparent)
            .then(click).semantics(mergeDescendants = true) {}.chosen(selected)
            .padding(horizontal = Tokens.listPad),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        Text(
            time,
            Modifier.width(Tokens.sp24 * LocalDensity.current.fontScale.coerceAtLeast(1f)).alignByBaseline(),
            style = Type.subheadline,
            color = c.fgMuted,
            maxLines = 1
        )
        TimelineRail(icon, last)
        Column(Modifier.weight(1f).alignByBaseline().padding(vertical = timelinePad)) {
            Text(title, style = Type.body, color = c.fg)
            if (meta != null) {
                Text(meta, style = Type.meta, color = c.metaFg)
            }
        }
    }
}

private val timelinePad = Tokens.sp8 + Tokens.sp1

// Half the height of a line of text, as a share of its size.
private const val HALF_LINE = 0.6f

@Composable
private fun TimelineRail(icon: String?, last: Boolean) {
    val c = palette
    val middle = timelinePad + with(LocalDensity.current) { Type.body.fontSize.toDp() } * HALF_LINE
    Column(
        Modifier.width(Tokens.iconSm).fillMaxHeight(),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        if (icon != null) {
            val top = middle - Tokens.iconSm / 2
            TileworkIcon(icon, null, Tokens.iconSm, Modifier.padding(top = top), tint = c.fgMuted)
        } else {
            val top = middle - Tokens.dot / 2
            Box(Modifier.padding(top = top).size(Tokens.dot).clip(CircleShape).background(c.fgMuted))
        }
        if (!last) Box(Modifier.weight(1f).width(Tokens.hairline).background(c.border))
    }
}

/**
 * The height of the first line of a [RailRow]. It is below the 48dp touch size because a timeline has many small
 * steps.
 */
public val railRowH: Dp = Tokens.controlMd

/**
 * One step of a compact timeline: a dot on a line, with a still [ring] around it while the step runs, then your
 * content.
 *
 * @param dot The colour of the dot.
 * @param ring The colour around the dot while the step runs; null for none.
 * @param label What TalkBack reads for the dot.
 * @param content What the step did.
 * @sample io.github.anshuman13.tilework.samples.RailRowSample
 */
@Composable
public fun RailRow(
    dot: Color,
    ring: Color?,
    label: String,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    val c = palette
    Row(modifier.fillMaxWidth().height(IntrinsicSize.Min)) {
        Box(Modifier.width(Tokens.dot + Tokens.sp2).fillMaxHeight(), contentAlignment = Alignment.TopCenter) {
            Box(Modifier.fillMaxHeight().width(Tokens.hairline).background(c.border))
            Box(Modifier.height(railRowH), contentAlignment = Alignment.Center) {
                Box(
                    Modifier.size(Tokens.dot + Tokens.sp2).clip(CircleShape).background(ring ?: Color.Transparent)
                        .semantics { contentDescription = label },
                    contentAlignment = Alignment.Center
                ) { Box(Modifier.size(Tokens.dot).clip(CircleShape).background(dot)) }
            }
        }
        Column(Modifier.weight(1f).padding(start = Tokens.sp4), content = content)
    }
}

/** How far a step of [Steps] is. */
public enum class StepState { Todo, Current, Done, Failed }

/** One step of [Steps]. */
public class Step(
    /** What is done in this step. */
    public val title: String,
    /** How far it is. */
    public val state: StepState = StepState.Todo,
    /** A muted line under the title. */
    public val meta: String? = null,
    /** What belongs to the step, such as a button; usually only for the current one. */
    public val content: (@Composable ColumnScope.() -> Unit)? = null
)

/**
 * The steps of a task under each other, numbered, with the one people are at.
 *
 * @param steps The steps, in their order.
 * @sample io.github.anshuman13.tilework.samples.StepsSample
 */
@Composable
public fun Steps(steps: List<Step>, modifier: Modifier = Modifier) {
    // The mark stands beside the first line of the title.
    val line = with(LocalDensity.current) { Type.body.lineHeight.toDp() }
    val top = ((line - Tokens.leadWidth) / 2).coerceAtLeast(0.dp)
    Column(modifier.fillMaxWidth().padding(horizontal = Tokens.listPad)) {
        steps.forEachIndexed { i, step ->
            Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    StepMark(step.state, i + 1, steps.size, Modifier.padding(top = top))
                    if (i < steps.lastIndex) {
                        VerticalDivider(Modifier.weight(1f))
                    }
                }
                StepBody(step, Modifier.weight(1f).padding(bottom = if (i < steps.lastIndex) Tokens.sp12 else 0.dp))
            }
        }
    }
}

@Composable
private fun StepBody(step: Step, modifier: Modifier = Modifier) {
    Column(modifier.padding(top = Tokens.sp1), verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        Text(
            step.title,
            style = if (step.state == StepState.Current) Type.headline else Type.body,
            color = if (step.state == StepState.Todo) palette.fgMuted else palette.fg
        )
        if (step.meta != null) Text(step.meta, role = TextRole.Meta)
        step.content?.invoke(this)
    }
}

@Composable
private fun StepMark(state: StepState, number: Int, of: Int, modifier: Modifier = Modifier) {
    val c = palette
    val s = LocalStrings.current
    val word = when (state) {
        StepState.Todo -> s.notStarted
        StepState.Current -> s.current
        StepState.Done -> s.done
        StepState.Failed -> s.failed
    }
    val spoken = s.stepOf.replace("%1", "$number").replace("%2", "$of")
    val (fill, edge, fg) = when (state) {
        StepState.Todo -> Triple(c.bg, c.borderStrong, c.fgMuted)
        StepState.Current -> Triple(c.bg, c.fg, c.fg)
        StepState.Done -> Triple(c.primary, c.primary, c.onPrimary)
        StepState.Failed -> Triple(c.errContainer, c.err, c.onErrContainer)
    }
    Box(
        modifier.size(Tokens.leadWidth).clip(CircleShape).background(fill)
            .border(if (state == StepState.Current) Tokens.strokeBold else Tokens.hairline, edge, CircleShape)
            .clearAndSetSemantics { contentDescription = "$spoken, $word" },
        contentAlignment = Alignment.Center
    ) {
        when (state) {
            StepState.Done -> TileworkIcon("check", null, Tokens.iconSm, tint = fg)
            StepState.Failed -> TileworkIcon("close", null, Tokens.iconSm, tint = fg)
            else -> OneSize("$number", fg)
        }
    }
}

// A number in a circle or ring of a fixed size does not grow with the text size of the phone.
@Composable
internal fun OneSize(text: String, color: Color, modifier: Modifier = Modifier) {
    val size = with(LocalDensity.current) { Tokens.sp6.toSp() }
    Text(text, modifier, style = Type.label.copy(fontSize = size, lineHeight = size), color = color)
}

package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlin.math.roundToInt

/** One value on one day; [day] is an ISO date such as 2026-01-31. */
public data class ChartPoint(
    /** An ISO date, such as 2026-01-31. */
    public val day: String,
    /** The value on that day. */
    public val value: Double
)

/** One line of a [LineChart]; a [label] puts its name beside the line or in the legend. */
@Immutable
public data class ChartSeries(
    /** Tells this series from the others. */
    public val key: String,
    /** The name in the legend; empty for none. */
    public val label: String = "",
    /** The colour of the line, usually from [chartColor]. */
    public val color: Color,
    /** The values, in the order of their days. */
    public val points: List<ChartPoint>
)

/** A triangle on the first line of a [LineChart]: up for the [kind] "buy", down for any other. */
public data class ChartMarker(
    /** The day of the mark, an ISO date. */
    public val day: String,
    /** "buy" points up, any other points down. */
    public val kind: String,
    /** What the tooltip says about the mark. */
    public val label: String = ""
)

/** One bar of a [BarChart]. */
public data class BarRow(
    /** What `onSelect` gets when this bar is tapped. */
    public val key: String,
    /** The name beside the bar. */
    public val label: String,
    /** The length of the bar; it can be below zero. */
    public val value: Double
)

/** One step of a [CurveChart], with a value for each line; null leaves the line out there. */
@Immutable
public data class CurvePoint(
    /** The name of the step under the chart. */
    public val label: String,
    /** One value for each line, in the order of the lines. */
    public val values: List<Double?>
)

/** The name and colour of one line of a [CurveChart] or one bar of [PairBars]. */
public data class CurveLine(
    /** The name in the legend. */
    public val label: String,
    /** The colour, usually from [chartColor]. */
    public val color: Color
)

/** One row of [PairBars], with a value for each series. */
@Immutable
public data class PairRow(
    /** Tells this row from the others. */
    public val key: String,
    /** The name of the row. */
    public val label: String,
    /** One value for each series, in the order of the series; one below zero has no bar. */
    public val values: List<Double?>
)

private val LINE = Tokens.strokeBold
private val SPARK_LINE = Tokens.stroke
private val MARKER = Tokens.strokeBold * 5
private val RING = Tokens.strokeBold
private val BAR_H = Tokens.sp6
private val SPARK_W = Tokens.sp16 * 2
private val SPARK_H = Tokens.sp12
private const val AREA_ALPHA = 0.16f
private val tnum = TextStyle(fontFeatureSettings = "tnum").asValue()
private val CHART_DAY = DateTimeFormatter.ofPattern("d MMM yyyy", Locale.ENGLISH)
private fun chartDay(day: String) = runCatching { LocalDate.parse(day).format(CHART_DAY) }.getOrDefault(day)
private fun epochDay(day: String) = runCatching { LocalDate.parse(day).toEpochDay() }.getOrDefault(0L)

/** The colour of series number [i], from 0; after the sixth it is grey. */
@Composable
public fun chartColor(i: Int): Color = listOf(
    palette.chart1,
    palette.chart2,
    palette.chart3,
    palette.chart4,
    palette.chart5,
    palette.chart6
).getOrElse(i) { palette.fgMuted }

// Plot geometry as fractions of the plot (x 0..1 by time, y 0.05..0.95 with the high at the top).
// On log, equal vertical distances are equal percentage moves; a series with a value at or below zero stays linear.
internal class LinePlot(val days: List<String>, val lo: Double, val hi: Double, log: Boolean = false) {
    private val t0 = days.firstOrNull()?.let(::epochDay) ?: 0L
    private val tSpan = if (days.size > 1) epochDay(days.last()) - t0 else 0L
    private val f: (Double) -> Double = if (log && lo > 0) { v -> kotlin.math.ln(v) } else { v -> v }
    private val flo = f(lo)
    private val span = (f(hi) - flo).let { if (it == 0.0) 1.0 else it }
    fun x(day: String): Float = if (tSpan == 0L) 0.5f else ((epochDay(day) - t0).toFloat() / tSpan)
    fun y(v: Double): Float = (0.95 - (f(v) - flo) / span * 0.9).toFloat()
}

internal fun linePlot(series: List<ChartSeries>, baseline: Double? = null, log: Boolean = false): LinePlot {
    val pts = series.flatMap { it.points }
    val values = pts.map { it.value } + listOfNotNull(baseline)
    return LinePlot(pts.map { it.day }.distinct().sorted(), values.minOrNull() ?: 0.0, values.maxOrNull() ?: 0.0, log)
}

internal fun spreadLabels(ys: List<Float>, gap: Float, max: Float): List<Float> {
    val order = ys.indices.sortedBy { ys[it] }
    val p = order.map { ys[it] }.toMutableList()
    for (k in 1 until p.size) p[k] = maxOf(p[k], p[k - 1] + gap)
    for (k in p.indices.reversed()) p[k] = maxOf(0f, minOf(p[k], if (k < p.size - 1) p[k + 1] - gap else max))
    val out = ys.toMutableList()
    order.forEachIndexed { k, i -> out[i] = p[k] }
    return out
}

internal fun valueOn(points: List<ChartPoint>, day: String): Double? {
    var v: Double? = null
    for (p in points) {
        if (p.day > day) break
        v = p.value
    }
    return v
}

internal fun nearestDay(days: List<String>, frac: Float): String? {
    if (days.isEmpty()) return null
    val t0 = epochDay(days.first())
    val t = t0 + frac * (epochDay(days.last()) - t0)
    return days.minBy { kotlin.math.abs(epochDay(it) - t) }
}

private fun DrawScope.linePath(points: List<Pair<Float, Float>>, color: Color, width: Float, dashed: Boolean = false) {
    if (points.isEmpty()) return
    val path = Path()
    points.forEachIndexed { i, (x, y) ->
        if (i == 0) {
            path.moveTo(
                x * size.width,
                y * size.height
            )
        } else {
            path.lineTo(x * size.width, y * size.height)
        }
    }
    if (points.size == 1) path.relativeLineTo(1f, 0f)
    drawPath(
        path,
        color,
        style = Stroke(
            width,
            cap = StrokeCap.Round,
            join = StrokeJoin.Round,
            pathEffect = if (dashed) PathEffect.dashPathEffect(floatArrayOf(width * 3, width * 2)) else null
        )
    )
}

private fun DrawScope.triangle(cx: Float, cy: Float, r: Float, up: Boolean, fill: Color, ring: Color, ringW: Float) {
    val p = Path().apply {
        if (up) {
            moveTo(cx, cy - r)
            lineTo(cx + r, cy + r * 0.8f)
            lineTo(cx - r, cy + r * 0.8f)
        } else {
            moveTo(cx, cy + r)
            lineTo(cx + r, cy - r * 0.8f)
            lineTo(cx - r, cy - r * 0.8f)
        }
        close()
    }
    drawPath(p, ring, style = Stroke(ringW * 2, join = StrokeJoin.Round))
    drawPath(p, fill)
}

/**
 * The small colour square that names a series in a legend of your own.
 *
 * @param color The colour of the series.
 * @sample io.github.anshuman13.tilework.samples.SwatchSample
 */
@Composable
public fun Swatch(color: Color, modifier: Modifier = Modifier): Unit = Box(
    modifier.size(Tokens.sp4).clip(RoundedCornerShape(Tokens.radiusSm)).background(color)
)

/**
 * Names and colours of the series, on one line that scrolls sideways; [LineChart] shows its own.
 *
 * @param series The lines to name.
 * @sample io.github.anshuman13.tilework.samples.LegendSample
 */
@Composable
public fun Legend(series: List<ChartSeries>, modifier: Modifier = Modifier) {
    Row(
        modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
    ) {
        series.forEach { s ->
            Row(
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp2),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Swatch(s.color)
                Text(s.label, style = Type.caption, color = palette.fg)
            }
        }
    }
}

/**
 * The line in place of a chart that has no values.
 *
 * @param text What the line says.
 * @sample io.github.anshuman13.tilework.samples.ChartEmptySample
 */
@Composable
public fun ChartEmpty(modifier: Modifier = Modifier, text: String = LocalStrings.current.nothingToShow): Unit = Text(
    text,
    modifier.padding(vertical = Tokens.sp4),
    style = Type.caption,
    color = palette.fgMuted
)

/**
 * The line in place of a chart whose values are on the way.
 *
 * @param text What the line says.
 * @sample io.github.anshuman13.tilework.samples.ChartLoadingSample
 */
@Composable
public fun ChartLoading(modifier: Modifier = Modifier, text: String = LocalStrings.current.loading): Unit = Text(
    text,
    modifier.padding(vertical = Tokens.sp4).semantics { contentDescription = text },
    style = Type.caption,
    color = palette.fgMuted
)

/**
 * The first and last label of an axis, for a chart you draw yourself.
 *
 * @param start The first label.
 * @param end The last label.
 * @param vertical Puts the labels under each other, for the axis at the side.
 * @sample io.github.anshuman13.tilework.samples.AxisSample
 */
@Composable
public fun Axis(start: String, end: String, modifier: Modifier = Modifier, vertical: Boolean = false) {
    if (vertical) {
        Column(modifier.fillMaxHeight(), verticalArrangement = Arrangement.SpaceBetween) {
            Text(start, style = Type.caption.merge(tnum), color = palette.fgMuted)
            Text(end, style = Type.caption.merge(tnum), color = palette.fgMuted)
        }
    } else {
        Row(modifier.fillMaxWidth()) {
            Text(start, Modifier.weight(1f), style = Type.caption, color = palette.fgMuted)
            Text(end, style = Type.caption, color = palette.fgMuted)
        }
    }
}

/** One value in a [ChartTooltip]. */
public data class TooltipRow(
    /** Tells this row from the others. */
    public val key: String,
    /** The value as text. */
    public val value: String,
    /** The name of the value; empty for none. */
    public val label: String = "",
    /** The colour square before the row; null for none. */
    public val color: Color? = null
)

/**
 * The values at the touched place, for a chart you draw yourself; [LineChart] shows its own.
 *
 * @param title The day or place that was touched.
 * @param rows The values there.
 * @param notes More lines under the values.
 * @sample io.github.anshuman13.tilework.samples.ChartTooltipSample
 */
@Composable
public fun ChartTooltip(
    title: String,
    rows: List<TooltipRow>,
    modifier: Modifier = Modifier,
    notes: List<String> = emptyList()
) {
    Column(
        modifier.background(palette.raised, RoundedCornerShape(Tokens.radiusSm))
            .border(Tokens.hairline, palette.border, RoundedCornerShape(Tokens.radiusSm)).padding(Tokens.sp4),
        verticalArrangement = Arrangement.spacedBy(Tokens.gapXs),
    ) {
        Text(title, style = Type.caption.asValue(), color = palette.fgMuted)
        rows.forEach { r ->
            Row(
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp2),
                verticalAlignment = Alignment.CenterVertically
            ) {
                r.color?.let { Swatch(it) }
                if (r.label.isNotEmpty()) Text(r.label, style = Type.caption, color = palette.fg)
                Text(r.value, style = Type.caption.merge(tnum), color = palette.fg)
            }
        }
        notes.forEach { Text(it, style = Type.caption, color = palette.fg) }
    }
}

/**
 * Values over days, one line for each series; a touch shows the values of that day.
 *
 * @param series The lines.
 * @param format Writes a value as text.
 * @param label What the chart shows. TalkBack reads it.
 * @param markers Triangles on the first line, for days when something happened.
 * @param baseline A dashed line at this value.
 * @param log Uses a scale where equal distances are equal percentages.
 * @param area Fills the space under the line, when there is only one.
 * @sample io.github.anshuman13.tilework.samples.LineChartSample
 */
@Composable
public fun LineChart(
    series: List<ChartSeries>,
    format: (Double) -> String,
    label: String,
    modifier: Modifier = Modifier,
    markers: List<ChartMarker> = emptyList(),
    baseline: Double? = null,
    log: Boolean = false,
    area: Boolean = false
) {
    val shown = series.filter { it.points.isNotEmpty() }
    val plot = remember(shown, baseline, log) { linePlot(shown, baseline, log) }
    if (plot.days.isEmpty()) {
        ChartEmpty(modifier, text = LocalStrings.current.noValuesInRange)
        return
    }
    val named = shown.filter { it.label.isNotEmpty() }
    val legend = named.size > 3
    var touch by remember { mutableStateOf<String?>(null) }
    val base = palette.chartGrid
    val cross = palette.fgMuted
    val markerFill = palette.fg
    val ring = palette.bg
    LeftToRight(modifier) {
        if (legend) Legend(named)
        Text(format(plot.hi), style = Type.caption.merge(tnum), color = palette.fgMuted)
        Row(Modifier.fillMaxWidth().height(Tokens.spark), horizontalArrangement = Arrangement.spacedBy(Tokens.gapXs)) {
            Box(Modifier.weight(1f).fillMaxHeight()) {
                Canvas(
                    Modifier.fillMaxWidth().height(
                        Tokens.spark
                    ).semantics { contentDescription = label }.pointerInput(plot) {
                        awaitEachGesture {
                            val down = awaitFirstDown()
                            touch = nearestDay(plot.days, (down.position.x / size.width).coerceIn(0f, 1f))
                            while (true) {
                                val ev = awaitPointerEvent()
                                val c = ev.changes.firstOrNull() ?: break
                                if (!c.pressed) break
                                touch = nearestDay(plot.days, (c.position.x / size.width).coerceIn(0f, 1f))
                            }
                            touch = null
                        }
                    },
                ) {
                    val by = plot.y(baseline ?: plot.lo) * size.height
                    if (area && shown.size == 1 && shown[0].points.size > 1) {
                        val pts = shown[0].points
                        val fill = Path().apply {
                            pts.forEachIndexed { i, p ->
                                val px = plot.x(p.day) * size.width
                                val py = plot.y(p.value) * size.height
                                if (i == 0) moveTo(px, py) else lineTo(px, py)
                            }
                            lineTo(plot.x(pts.last().day) * size.width, by)
                            lineTo(plot.x(pts.first().day) * size.width, by)
                            close()
                        }
                        drawPath(fill, shown[0].color.copy(alpha = AREA_ALPHA))
                    }
                    val dash = Tokens.sp2.toPx()
                    drawLine(
                        if (baseline == null) base else cross,
                        Offset(0f, by),
                        Offset(size.width, by),
                        Tokens.hairline.toPx(),
                        pathEffect = if (baseline == null) null else PathEffect.dashPathEffect(floatArrayOf(dash, dash))
                    )
                    shown.forEach { s ->
                        linePath(
                            s.points.map { plot.x(it.day) to plot.y(it.value) },
                            s.color,
                            LINE.toPx()
                        )
                    }
                    touch?.let { d ->
                        val x = plot.x(d) * size.width
                        drawLine(
                            cross,
                            Offset(x, 0f),
                            Offset(x, size.height),
                            Tokens.hairline.toPx()
                        )
                    }
                    val first = shown.first().points
                    markers.forEach { m ->
                        val v = valueOn(first, m.day) ?: return@forEach
                        triangle(
                            plot.x(m.day) * size.width,
                            plot.y(v) * size.height,
                            MARKER.toPx() / 2,
                            m.kind == "buy",
                            markerFill,
                            ring,
                            RING.toPx()
                        )
                    }
                }
                touch?.let { d ->
                    ChartTooltip(
                        chartDay(d),
                        shown.mapNotNull { s ->
                            valueOn(s.points, d)?.let { TooltipRow(s.key, format(it), s.label, s.color) }
                        },
                        Modifier.align(if (plot.x(d) > 0.5f) Alignment.TopStart else Alignment.TopEnd),
                        markers.filter { it.day == d && it.label.isNotEmpty() }.map { it.label },
                    )
                }
            }
            if (!legend && named.isNotEmpty()) {
                EndLabels(named.map { CurveLine(it.label, it.color) to plot.y(it.points.last().value) })
            }
        }
        Text(format(plot.lo), style = Type.caption.merge(tnum), color = palette.fgMuted)
        Axis(chartDay(plot.days.first()), chartDay(plot.days.last()))
    }
}

// Time runs from left to right in every language, so the days stay under their points.
@Composable
private fun LeftToRight(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
    Box(modifier, propagateMinConstraints = true) {
        CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2), content = content)
        }
    }

// The names beside bars and lines grow with the text size, but leave room for what they name.
private const val NAMES_SHARE = 0.45f

private fun Modifier.nameColumn() = layout { name, room ->
    val usual = (Tokens.leadWidth * 3).toPx() * fontScale.coerceAtLeast(1f)
    val wide = if (room.hasBoundedWidth) minOf(usual, room.maxWidth * NAMES_SHARE) else usual
    val shown = name.measure(room.copy(minWidth = wide.roundToInt(), maxWidth = wide.roundToInt()))
    layout(shown.width, shown.height) { shown.place(0, 0) }
}

// Labels centred at their part of the width, 0 to 1. When they do not all fit it leaves out every second one, or more.
@Composable
private fun AxisLabels(labels: List<Pair<Float, String>>, style: TextStyle) = Layout({
    labels.forEach { (_, text) -> Text(text, style = style, color = palette.fgMuted, maxLines = 1) }
}, Modifier.fillMaxWidth()) { parts, room ->
    val shown = parts.map { it.measure(Constraints()) }
    val left = shown.zip(labels) { label, (at, _) ->
        val free = maxOf(0, room.maxWidth - label.width)
        (at * room.maxWidth - label.width / 2f).roundToInt().coerceIn(0, free)
    }
    val last = shown.lastIndex
    val step = (1..last).filter { last % it == 0 }.firstOrNull { step ->
        (step..last step step).all { left[it - step] + shown[it - step].width + Tokens.sp2.roundToPx() <= left[it] }
    } ?: maxOf(1, last)
    layout(room.maxWidth, shown.maxOfOrNull { it.height } ?: 0) {
        for (i in 0..last step step) shown[i].placeRelative(left[i], 0)
    }
}

// The names of lines at the height where each line ends, moved apart when they would touch.
@Composable
private fun EndLabels(ends: List<Pair<CurveLine, Float>>) {
    val line = with(LocalDensity.current) { Type.caption.lineHeight.toDp() }
    val labelY = spreadLabels(ends.map { it.second }, maxOf(0.14f, line / Tokens.spark), 1f)
    Box(Modifier.besideName().height(Tokens.spark)) {
        ends.forEachIndexed { i, (end, _) ->
            Row(
                Modifier.offset(y = Tokens.spark * labelY[i] - line / 2),
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp2),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Swatch(end.color)
                Text(
                    end.label,
                    style = Type.caption,
                    color = palette.fg,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}

private fun barPath(x0: Float, w: Float, h: Float, rad: Float, neg: Boolean): Path {
    val r = androidx.compose.ui.geometry.CornerRadius(rad)
    val z = androidx.compose.ui.geometry.CornerRadius.Zero
    return Path().apply {
        addRoundRect(
            androidx.compose.ui.geometry.RoundRect(
                androidx.compose.ui.geometry.Rect(x0, 0f, x0 + w, h),
                topLeft = if (neg) r else z,
                bottomLeft = if (neg) r else z,
                topRight = if (neg) z else r,
                bottomRight = if (neg) z else r
            )
        )
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawBar(
    v: Double,
    zero: Float,
    span: Double,
    color: Color,
    base: Color
) {
    val zx = zero * size.width
    val bw = (kotlin.math.abs(v) / span).toFloat() * size.width
    if (bw > 0f) {
        val rad = Tokens.sp2.toPx().coerceAtMost(bw / 2)
        drawPath(barPath(if (v < 0) zx - bw else zx, bw, size.height, rad, v < 0), color)
    }
    drawLine(base, Offset(zx, 0f), Offset(zx, size.height), Tokens.hairline.toPx())
}

/**
 * Compares named values, gains to the right and losses to the left; [plain] when the sign means nothing.
 *
 * @param rows The bars, in the order they show.
 * @param format Writes a value as text.
 * @param label What the chart shows. TalkBack reads it.
 * @param onSelect Gets the `key` of a tapped bar; null when a tap does nothing.
 * @param plain Gives all bars one colour.
 * @sample io.github.anshuman13.tilework.samples.BarChartSample
 */
@Composable
public fun BarChart(
    rows: List<BarRow>,
    format: (Double) -> String,
    label: String,
    modifier: Modifier = Modifier,
    onSelect: ((String) -> Unit)? = null,
    plain: Boolean = false
) {
    if (rows.isEmpty()) {
        ChartEmpty(modifier)
        return
    }
    val lo = minOf(0.0, rows.minOf { it.value })
    val hi = maxOf(0.0, rows.maxOf { it.value })
    val span = if (hi - lo == 0.0) 1.0 else hi - lo
    val zero = (-lo / span).toFloat()
    Column(modifier.semantics { contentDescription = label }, verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        rows.forEach { r -> BarLine(r, format(r.value), zero, span, plain, onSelect) }
    }
}

@Composable
private fun BarLine(
    r: BarRow,
    value: String,
    zero: Float,
    span: Double,
    plain: Boolean,
    onSelect: ((String) -> Unit)?
) {
    val tone = if (plain) 0.0 else Math.signum(r.value)
    val bar = if (plain) palette.primary else if (r.value < 0) palette.loss else palette.gain
    val base = palette.chartGrid
    Row(
        modifier = pickRow(onSelect, r.key),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        OneLine(
            r.label,
            Modifier.nameColumn(),
            style = Type.caption,
            color = palette.fg,
            inRow = onSelect != null
        )
        Canvas(Modifier.weight(1f).height(BAR_H).turned()) { drawBar(r.value, zero, span, bar, base) }
        Text(
            if (tone > 0) "+$value" else value,
            style = Type.caption.merge(tnum),
            color = if (tone == 0.0) palette.fg else bar
        )
    }
}

/**
 * Compares two or more values in each row; a tap on a row shows the numbers.
 *
 * @param rows The groups of bars.
 * @param series The name and colour of each bar in a group.
 * @param format Writes a value as text.
 * @param label What the chart shows. TalkBack reads it.
 * @sample io.github.anshuman13.tilework.samples.PairBarsSample
 */
@Composable
public fun PairBars(
    rows: List<PairRow>,
    series: List<CurveLine>,
    format: (Double) -> String,
    label: String,
    modifier: Modifier = Modifier
) {
    if (rows.isEmpty()) {
        ChartEmpty(modifier)
        return
    }
    val hi = rows.flatMap { it.values }.maxOf { maxOf(0.0, it ?: 0.0) }.takeIf { it > 0 } ?: 1.0
    var open by remember { mutableStateOf<String?>(null) }
    Column(modifier.semantics { contentDescription = label }, verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        Legend(series.map { ChartSeries(it.label, it.label, it.color, emptyList()) })
        rows.forEach { r ->
            Column(
                Modifier.fillMaxWidth().clickable { open = if (open == r.key) null else r.key }
                    .heightIn(min = Tokens.touch),
                verticalArrangement = Arrangement.Center
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
                ) {
                    OneLine(
                        r.label,
                        Modifier.nameColumn(),
                        style = Type.caption,
                        color = palette.fg,
                        inRow = true
                    )
                    Canvas(Modifier.weight(1f).height(BAR_H + Tokens.gapXs * 3).turned()) {
                        val h = (size.height - Tokens.gapXs.toPx()) / series.size.coerceAtLeast(1)
                        series.forEachIndexed { i, s ->
                            val w = (maxOf(0.0, r.values.getOrNull(i) ?: 0.0) / hi).toFloat() * size.width
                            if (w > 0f) {
                                drawRoundRect(
                                    s.color,
                                    Offset(0f, i * (h + Tokens.gapXs.toPx())),
                                    androidx.compose.ui.geometry.Size(w, h),
                                    androidx.compose.ui.geometry.CornerRadius(Tokens.gapXs.toPx())
                                )
                            }
                        }
                    }
                }
                if (open == r.key) {
                    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                        Spacer(Modifier.nameColumn())
                        Text(
                            series.mapIndexed { i, s -> "${s.label} ${r.values.getOrNull(i)?.let(format) ?: "-"}" }
                                .joinToString(" · "),
                            style = Type.caption.merge(tnum),
                            color = palette.fgMuted,
                        )
                    }
                }
            }
        }
    }
}

/** One part of a [ShareBar]; [share] is 0 to 1. */
public data class ShareSlice(
    /** Tells this part from the others. */
    public val key: String,
    /** The name of the part. */
    public val label: String,
    /** The value itself, shown as text. */
    public val value: Double,
    /** The part of the whole, from 0 to 1. */
    public val share: Double
)

/**
 * Shares of a whole as one split bar, with label, value and percent under it; hidden below [min] rows.
 *
 * @param label What is split. TalkBack reads it.
 * @param rows The parts, the largest first.
 * @param format Writes a value as text.
 * @param min The fewest parts it shows for.
 * @sample io.github.anshuman13.tilework.samples.ShareBarSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun ShareBar(
    label: String,
    rows: List<ShareSlice>,
    format: (Double) -> String,
    modifier: Modifier = Modifier,
    min: Int = 2
) {
    if (rows.size < min) return
    Column(modifier) {
        PartBar(
            rows.mapIndexed { i, r -> BarPart(chartColor(i), r.share.toFloat()) },
            Modifier.padding(top = Tokens.sp4)
        )
        FlowRow(
            Modifier.fillMaxWidth().padding(top = Tokens.sp4),
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp6),
            verticalArrangement = Arrangement.spacedBy(Tokens.sp2),
            itemVerticalAlignment = Alignment.CenterVertically
        ) {
            Text(label, style = Type.label, color = palette.fgMuted)
            rows.forEachIndexed { i, r ->
                Row(
                    Modifier.asOne(),
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp2),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Swatch(chartColor(i))
                    Text(r.label, style = Type.caption, color = palette.fg)
                    Text(format(r.value), style = Type.caption.merge(tnum), color = palette.fgMuted)
                    Text("${Math.round(r.share * 100)}%", style = Type.caption.merge(tnum), color = palette.fgMuted)
                }
            }
        }
    }
}

/**
 * A small line without axes for a list row; [up] picks the gain or loss colour, null is grey.
 *
 * @param closes The values, from old to new.
 * @param up The gain colour for true, the loss colour for false, grey for null.
 * @sample io.github.anshuman13.tilework.samples.SparklineSample
 */
@Composable
public fun Sparkline(closes: List<Double>, up: Boolean?, modifier: Modifier = Modifier) {
    val color = when (up) { true -> palette.gain
        false -> palette.loss
        null -> palette.fgMuted }
    Canvas(modifier.size(SPARK_W, SPARK_H)) {
        val c = closes
        if (c.size < 2) return@Canvas
        val lo = c.min()
        val span = (c.max() - lo).takeIf { it != 0.0 } ?: 1.0
        linePath(
            c.mapIndexed { i, v -> i.toFloat() / (c.size - 1) to (0.95 - (v - lo) / span * 0.9).toFloat() },
            color,
            SPARK_LINE.toPx()
        )
    }
}

/**
 * Values over named steps in place of days; the first line is solid with dots, the others are dashed.
 *
 * @param points The steps, with a value for each line.
 * @param lines The name and colour of each line.
 * @param format Writes a value as text.
 * @param label What the chart shows. TalkBack reads it.
 * @sample io.github.anshuman13.tilework.samples.CurveChartSample
 */
@Composable
public fun CurveChart(
    points: List<CurvePoint>,
    lines: List<CurveLine>,
    format: (Double) -> String,
    label: String,
    modifier: Modifier = Modifier
) {
    val all = points.flatMap { it.values }.filterNotNull()
    if (all.isEmpty() || lines.isEmpty()) {
        ChartEmpty(modifier, text = LocalStrings.current.noValuesYet)
        return
    }
    val lo = all.min()
    val hi = all.max()
    val span = if (hi - lo == 0.0) 1.0 else hi - lo
    fun x(i: Int) = if (points.size > 1) i.toFloat() / (points.size - 1) else 0.5f
    fun y(v: Double) = (0.95 - (v - lo) / span * 0.9).toFloat()
    val base = palette.chartGrid
    val ring = palette.bg
    val ends = lines.mapIndexedNotNull { col, l ->
        points.mapNotNull { it.values.getOrNull(col) }.lastOrNull()?.let { l to y(it) }
    }
    LeftToRight(modifier) {
        Text(format(hi), style = Type.caption.merge(tnum), color = palette.fgMuted)
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
                Canvas(Modifier.fillMaxWidth().height(Tokens.spark).semantics { contentDescription = label }) {
                    val floor = 0.95f * size.height
                    drawLine(base, Offset(0f, floor), Offset(size.width, floor), Tokens.hairline.toPx())
                    lines.forEachIndexed { col, l ->
                        linePath(
                            points.mapIndexedNotNull { i, p -> p.values.getOrNull(col)?.let { x(i) to y(it) } },
                            l.color,
                            LINE.toPx(),
                            dashed = col > 0
                        )
                    }
                    points.forEachIndexed { i, p ->
                        val v = p.values.firstOrNull() ?: return@forEachIndexed
                        val c = Offset(x(i) * size.width, y(v) * size.height)
                        drawCircle(ring, MARKER.toPx() / 2 + RING.toPx(), c)
                        drawCircle(lines[0].color, MARKER.toPx() / 2, c)
                    }
                }
                Text(format(lo), style = Type.caption.merge(tnum), color = palette.fgMuted)
                AxisLabels(points.mapIndexed { i, p -> x(i) to p.label }, Type.caption)
            }
            EndLabels(ends)
        }
    }
}

/** One tile of a [Treemap]; [step] is -3 to 3, from the largest loss to the largest gain. */
public data class HeatTile(
    /** What `onOpen` gets when the tile is tapped. */
    public val key: String,
    /** How large the tile is, compared with the others. */
    public val value: Double,
    /** The short name on the tile. */
    public val symbol: String,
    /** The change, as text on the tile. */
    public val pct: String,
    /** The colour, from -3 for the largest loss to 3 for the largest gain. */
    public val step: Int,
    /** The full name, shown by a long press. */
    public val title: String
)
internal data class HeatRect(
    val key: String,
    val x: Double,
    val y: Double,
    val w: Double,
    val h: Double,
    val tile: HeatTile,
    val label: String
)

private const val GAP = 2.0
private fun textWidth(t: String) = t.length * 7.0 + 8

// Symbol and day % from 56x36 dp, the symbol alone from 32x20 dp, nothing below or when the text would not fit whole.
// With a larger text all of it has to be larger by [scale].
internal fun tileLabel(w: Double, h: Double, symbol: String, pct: String, scale: Double = 1.0): String {
    fun fits(text: String) = w >= textWidth(text) * scale
    val rows = h / scale
    return when {
        w >= 56 && rows >= 36 && fits(symbol) && fits(pct) -> "full"
        w >= 32 && rows >= 20 && fits(symbol) -> "symbol"
        else -> "none"
    }
}

// Lays the tiles out one gap larger than the box and trims a gap off each tile's right and bottom, so tiles sit GAP
// apart and flush with the box.
internal fun heatLayout(tiles: List<HeatTile>, width: Double, height: Double, scale: Double = 1.0): List<HeatRect> {
    val by = tiles.associateBy { it.key }
    return treemap(tiles.map { Tile(it.key, it.value) }, width + GAP, height + GAP).map { r ->
        val tile = by.getValue(r.key)
        val w = maxOf(0.0, r.w - GAP)
        val h = maxOf(0.0, r.h - GAP)
        HeatRect(r.key, r.x, r.y, w, h, tile, tileLabel(w, h, tile.symbol, tile.pct, scale))
    }
}

@Composable
internal fun heatColor(step: Int) = when (step) {
    -3 -> palette.heatLoss3
    -2 -> palette.heatLoss2
    -1 -> palette.heatLoss1
    1 -> palette.heatGain1
    2 -> palette.heatGain2
    3 -> palette.heatGain3
    else -> palette.heat0
}

/**
 * Tiles sized by value and coloured by change; a tap opens a tile, a long press shows its title below.
 *
 * @param tiles The tiles.
 * @param label What the map shows. TalkBack reads it.
 * @param onOpen Gets the `key` of a tapped tile.
 * @sample io.github.anshuman13.tilework.samples.TreemapSample
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
public fun Treemap(tiles: List<HeatTile>, label: String, onOpen: (String) -> Unit, modifier: Modifier = Modifier) {
    var readout by remember { mutableStateOf<String?>(null) }
    Column(modifier, verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        BoxWithConstraints(Modifier.fillMaxWidth().semantics { contentDescription = label }) {
            val width = maxWidth.value.toDouble()
            val height = (width * 0.55).coerceIn(260.0, 440.0)
            val scale = with(LocalDensity.current) { Type.caption.fontSize.toPx() / Tokens.sp6.toPx() }.toDouble()
            val rects = remember(tiles, width, scale) { heatLayout(tiles, width, height, scale) }
            Box(Modifier.fillMaxWidth().height(height.dp)) {
                rects.forEach { r ->
                    Box(
                        Modifier.offset(
                            r.x.dp,
                            r.y.dp
                        ).size(
                            r.w.dp,
                            r.h.dp
                        ).clip(RoundedCornerShape(Tokens.radiusSm)).background(heatColor(r.tile.step))
                            .combinedClickable(
                                onClickLabel = r.tile.title,
                                onLongClick = { readout = r.tile.title }
                            ) { onOpen(r.key) }
                            .semantics { contentDescription = r.tile.title },
                        contentAlignment = Alignment.Center,
                    ) {
                        if (r.label != "none") {
                            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                Text(r.tile.symbol, style = Type.caption, color = palette.heatInk, maxLines = 1)
                                if (r.label == "full") {
                                    Text(
                                        r.tile.pct,
                                        style = Type.caption.merge(tnum),
                                        color = palette.heatInk,
                                        maxLines = 1
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
        readout?.let { Text(it, style = Type.caption.merge(tnum), color = palette.fg) }
    }
}

private const val HEAT_STEPS = 7
private val LEGEND = listOf(1.0 to "-2%", 2.0 to "-1%", 3.5 to "0", 5.0 to "+1%", 6.0 to "+2%")

/**
 * What the colours of a [Treemap] mean; place it under the map.
 *
 * @sample io.github.anshuman13.tilework.samples.TreemapSample
 */
@Composable
public fun HeatLegend(modifier: Modifier = Modifier) {
    val label = LocalStrings.current.heatLegend
    Column(
        modifier.fillMaxWidth().semantics(mergeDescendants = true) { contentDescription = label },
        verticalArrangement = Arrangement.spacedBy(Tokens.gapXs)
    ) {
        Row(Modifier.fillMaxWidth().height(Tokens.sp4).clip(RoundedCornerShape(Tokens.radiusSm))) {
            (-3..3).forEach { s -> Box(Modifier.weight(1f).fillMaxHeight().background(heatColor(s))) }
        }
        AxisLabels(LEGEND.map { (at, text) -> (at / HEAT_STEPS).toFloat() to text }, Type.caption.merge(tnum))
    }
}

// Squarified treemap geometry.
internal data class Tile(val key: String, val value: Double)

internal data class Rect(val key: String, val x: Double, val y: Double, val w: Double, val h: Double)

private const val CENTS = 100.0
private fun r2(n: Double) = Math.round(n * CENTS) / CENTS

private fun worst(row: List<Double>, side: Double): Double {
    val s = row.fold(0.0) { a, b -> a + b }
    return maxOf(side * side * row.max() / (s * s), s * s / (side * side * row.min()))
}

internal fun treemap(tiles: List<Tile>, width: Double, height: Double): List<Rect> {
    val items = tiles.filter { it.value > 0 }.sortedByDescending { it.value }
    val total = items.fold(0.0) { a, t -> a + t.value }
    if (total == 0.0 || width <= 0 || height <= 0) return emptyList()
    val areas = items.map { it.value * width * height / total }
    val out = mutableListOf<Rect>()
    var x = 0.0
    var y = 0.0
    var w = width
    var h = height
    var i = 0
    while (i < items.size) {
        val side = minOf(w, h)
        val row = mutableListOf(areas[i])
        var j = i + 1
        while (j < items.size && worst(row + areas[j], side) <= worst(row, side)) row.add(areas[j++])
        val thick = row.fold(0.0) { a, b -> a + b } / side
        val across = w >= h
        var at = if (across) y else x
        row.forEachIndexed { k, area ->
            val len = area / thick
            val key = items[i + k].key
            out.add(
                if (across) {
                    Rect(
                        key,
                        r2(x),
                        r2(at),
                        r2(thick),
                        r2(len)
                    )
                } else {
                    Rect(key, r2(at), r2(y), r2(len), r2(thick))
                }
            )
            at += len
        }
        if (across) {
            x += thick
            w -= thick
        } else {
            y += thick
            h -= thick
        }
        i = j
    }
    return out
}

// TalkBack reads a name and its values in one go.
private fun Modifier.asOne() = semantics(mergeDescendants = true) {}

private fun pickRow(onSelect: ((String) -> Unit)?, key: String): Modifier = if (onSelect == null) {
    Modifier.asOne()
} else {
    Modifier.fillMaxWidth().heightIn(min = Tokens.touch).clickable { onSelect(key) }
}

/**
 * A sound level from 0 to 1 over time, newest on the right. [levels] is read while drawing, so only the line is
 * redrawn.
 *
 * @param levels Gives the levels, from 0 to 1, the newest last.
 * @sample io.github.anshuman13.tilework.samples.LevelLineSample
 */
@Composable
public fun LevelLine(levels: () -> List<Float>, modifier: Modifier = Modifier) {
    val color = palette.accentText
    val label = LocalStrings.current.listening
    Canvas(modifier.height(Tokens.sp12).semantics { contentDescription = label }) {
        val step = Tokens.sp2.toPx()
        val stroke = Tokens.strokeBold.toPx()
        val now = levels()
        for (i in 0 until (size.width / step).toInt()) {
            val level = now.getOrElse(now.size - 1 - i) { 0f }
            val half = maxOf(stroke / 2, level * (size.height - stroke) / 2)
            val x = size.width - stroke / 2 - i * step
            drawLine(color, Offset(x, center.y - half), Offset(x, center.y + half), stroke, StrokeCap.Round)
        }
    }
}

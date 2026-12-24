package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Axis
import io.github.anshuman13.tilework.BarChart
import io.github.anshuman13.tilework.BarPart
import io.github.anshuman13.tilework.BarRow
import io.github.anshuman13.tilework.ChartEmpty
import io.github.anshuman13.tilework.ChartLoading
import io.github.anshuman13.tilework.ChartPoint
import io.github.anshuman13.tilework.ChartSeries
import io.github.anshuman13.tilework.ChartTooltip
import io.github.anshuman13.tilework.CurveChart
import io.github.anshuman13.tilework.CurveLine
import io.github.anshuman13.tilework.CurvePoint
import io.github.anshuman13.tilework.HeatLegend
import io.github.anshuman13.tilework.HeatTile
import io.github.anshuman13.tilework.Legend
import io.github.anshuman13.tilework.LevelLine
import io.github.anshuman13.tilework.LineChart
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PairBars
import io.github.anshuman13.tilework.PairRow
import io.github.anshuman13.tilework.PartBar
import io.github.anshuman13.tilework.ShareBar
import io.github.anshuman13.tilework.ShareSlice
import io.github.anshuman13.tilework.Sparkline
import io.github.anshuman13.tilework.Swatch
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.TooltipRow
import io.github.anshuman13.tilework.Treemap
import io.github.anshuman13.tilework.chartColor

private val WEEK = listOf(8.0, 9.5, 9.0, 11.0, 12.5).mapIndexed { i, value -> ChartPoint("2026-05-0${i + 1}", value) }

@Composable
internal fun LineChartSample() {
    val degrees = listOf(8.0, 9.5, 9.0, 11.0, 12.5, 12.0, 14.0)
    val week = degrees.mapIndexed { i, value -> ChartPoint("2026-05-0${i + 1}", value) }
    LineChart(
        series = listOf(ChartSeries("oslo", "Oslo", chartColor(0), week)),
        format = { "$it°" },
        label = "Temperature in the first week of May, up from 8° to 14°",
        area = true
    )
}

@PreviewLightDark
@Composable
private fun LineChartPreview() = Framed { LineChartSample() }

@Composable
internal fun BarChartSample() {
    BarChart(
        rows = listOf(
            BarRow("mon", "Monday", 3.0),
            BarRow("tue", "Tuesday", 5.0),
            BarRow("wed", "Wednesday", 2.0)
        ),
        format = { "${it.toInt()}" },
        label = "Notes written on each day",
        plain = true
    )
}

@PreviewLightDark
@Composable
private fun BarChartPreview() = Framed { BarChartSample() }

@Composable
internal fun PairBarsSample() {
    PairBars(
        rows = listOf(
            PairRow("food", "Food", listOf(310.0, 280.0)),
            PairRow("trips", "Trips", listOf(90.0, 160.0))
        ),
        series = listOf(CurveLine("April", chartColor(0)), CurveLine("May", chartColor(1))),
        format = { "${it.toInt()}" },
        label = "Spending in April and May"
    )
}

@PreviewLightDark
@Composable
private fun PairBarsPreview() = Framed { PairBarsSample() }

@Composable
internal fun CurveChartSample() {
    CurveChart(
        points = listOf(
            CurvePoint("1 km", listOf(5.4, 5.8)),
            CurvePoint("2 km", listOf(5.2, 5.7)),
            CurvePoint("3 km", listOf(5.3, 5.5)),
            CurvePoint("4 km", listOf(null, 5.6))
        ),
        lines = listOf(
            CurveLine("Today", chartColor(0)),
            CurveLine("Last run", chartColor(1))
        ),
        format = { "$it min" },
        label = "Pace for each kilometre"
    )
}

@PreviewLightDark
@Composable
private fun CurveChartPreview() = Framed { CurveChartSample() }

@Composable
internal fun ShareBarSample() {
    ShareBar(
        label = "Storage",
        rows = listOf(
            ShareSlice("photos", "Photos", 6.0, 0.6),
            ShareSlice("music", "Music", 3.0, 0.3),
            ShareSlice("notes", "Notes", 1.0, 0.1)
        ),
        format = { "${it.toInt()} GB" }
    )
}

@PreviewLightDark
@Composable
private fun ShareBarPreview() = Framed { ShareBarSample() }

@Composable
internal fun SparklineSample() {
    Column {
        ListRow(
            "Steps",
            "Up this week",
            state = { Sparkline(listOf(6.0, 7.5, 7.0, 8.4), up = true) },
            fitState = true
        )
        ListRow(
            "Sleep",
            "Down this week",
            state = { Sparkline(listOf(7.8, 7.1, 7.3, 6.2), up = false) },
            fitState = true
        )
    }
}

@PreviewLightDark
@Composable
private fun SparklinePreview() = Framed { SparklineSample() }

@Composable
internal fun TreemapSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Treemap(
            tiles = listOf(
                HeatTile("beans", 40.0, "Beans", "+3%", 3, "Beans, up 3 percent"),
                HeatTile("kale", 25.0, "Kale", "+1%", 1, "Kale, up 1 percent"),
                HeatTile("dill", 15.0, "Dill", "0%", 0, "Dill, the same"),
                HeatTile("peas", 12.0, "Peas", "-1%", -1, "Peas, down 1 percent"),
                HeatTile("corn", 8.0, "Corn", "-3%", -3, "Corn, down 3 percent")
            ),
            label = "Harvest by plant, and the change since last year",
            onOpen = {}
        )
        HeatLegend()
    }
}

@PreviewLightDark
@Composable
private fun TreemapPreview() = Framed { TreemapSample() }

@Composable
internal fun LevelLineSample() {
    val levels = remember { List(80) { (it * 7 % 10) / 10f } }
    LevelLine(levels = { levels }, Modifier.fillMaxWidth())
}

@PreviewLightDark
@Composable
private fun LevelLinePreview() = Framed { LevelLineSample() }

@Composable
internal fun LegendSample() {
    Legend(
        listOf(
            ChartSeries("oslo", "Oslo", chartColor(0), WEEK),
            ChartSeries("turku", "Turku", chartColor(1), WEEK)
        )
    )
}

@PreviewLightDark
@Composable
private fun LegendPreview() = Framed { LegendSample() }

@Composable
internal fun SwatchSample() {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) {
        Swatch(chartColor(0))
        Text("Oslo", role = TextRole.Caption)
    }
}

@PreviewLightDark
@Composable
private fun SwatchPreview() = Framed { SwatchSample() }

@Composable
internal fun AxisSample() {
    Column {
        Sparkline(listOf(8.0, 9.5, 9.0, 11.0), up = null)
        Axis(start = "1 May", end = "4 May")
    }
}

@PreviewLightDark
@Composable
private fun AxisPreview() = Framed { AxisSample() }

@Composable
internal fun ChartTooltipSample() {
    ChartTooltip(
        "2 May",
        listOf(
            TooltipRow("oslo", "9.5°", "Oslo", chartColor(0)),
            TooltipRow("turku", "7°", "Turku", chartColor(1))
        ),
        notes = listOf("Rain all day")
    )
}

@PreviewLightDark
@Composable
private fun ChartTooltipPreview() = Framed { ChartTooltipSample() }

@Composable
internal fun ChartEmptySample() {
    ChartEmpty(text = "No runs this week")
}

@PreviewLightDark
@Composable
private fun ChartEmptyPreview() = Framed { ChartEmptySample() }

@Composable
internal fun ChartLoadingSample() {
    ChartLoading()
}

@PreviewLightDark
@Composable
private fun ChartLoadingPreview() = Framed { ChartLoadingSample() }

@Composable
internal fun PartBarSample() {
    val parts = listOf(0.6f, 0.3f, 0.1f)
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Text("6 of 10 GB are photos")
        PartBar(parts.mapIndexed { i, share -> BarPart(chartColor(i), share) })
    }
}

@PreviewLightDark
@Composable
private fun PartBarPreview() = Framed { PartBarSample() }

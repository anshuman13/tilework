package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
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
    val week = listOf(8.0, 9.5, 9.0, 11.0, 12.5).mapIndexed { i, value -> ChartPoint("2026-05-0${i + 1}", value) }
    LineChart(
        series = listOf(ChartSeries("oslo", "Oslo", chartColor(0), week)),
        format = { "$it°" },
        label = "Temperature in the first days of May, up from 8° to 12.5°",
        area = true
    )
}

@PreviewLightDark
@Composable
private fun LineChartPreview() = Framed { LineChartSample() }

@Composable
internal fun BarChartSample() {
    BarChart(
        rows = listOf(BarRow("mon", "Monday", 3.0), BarRow("tue", "Tuesday", 5.0)),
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
        rows = listOf(PairRow("food", "Food", listOf(310.0, 280.0)), PairRow("trips", "Trips", listOf(90.0, 160.0))),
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
            CurvePoint("3 km", listOf(5.3, null))
        ),
        lines = listOf(CurveLine("Today", chartColor(0)), CurveLine("Last run", chartColor(1))),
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
        rows = listOf(ShareSlice("photos", "Photos", 6.0, 0.75), ShareSlice("music", "Music", 2.0, 0.25)),
        format = { "${it.toInt()} GB" }
    )
}

@PreviewLightDark
@Composable
private fun ShareBarPreview() = Framed { ShareBarSample() }

@Composable
internal fun SparklineSample() {
    ListRow("Steps", state = { Sparkline(listOf(6.0, 7.5, 7.0, 8.4), up = true) }, fitState = true)
}

@PreviewLightDark
@Composable
private fun SparklinePreview() = Framed { SparklineSample() }

@Composable
internal fun TreemapSample() {
    Column {
        Treemap(
            tiles = listOf(
                HeatTile("a", 60.0, "NRD", "+1.2%", 2, "Nordlys Energy"),
                HeatTile("b", 30.0, "FJL", "-0.6%", -1, "Fjell Outdoor"),
                HeatTile("c", 10.0, "HAV", "0.0%", 0, "Havn Shipping")
            ),
            label = "Shares by size and change today",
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
    val levels = remember { mutableStateListOf(0.1f, 0.4f, 0.8f, 0.5f, 0.2f) }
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
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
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
    ChartTooltip("2 May", listOf(TooltipRow("oslo", "9.5°", "Oslo", chartColor(0))))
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
    PartBar(listOf(BarPart(chartColor(0), 0.6f), BarPart(chartColor(1), 0.3f), BarPart(chartColor(2), 0.1f)))
}

@PreviewLightDark
@Composable
private fun PartBarPreview() = Framed { PartBarSample() }

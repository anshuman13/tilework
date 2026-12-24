package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.Axis
import io.github.anshuman13.tilework.BarChart
import io.github.anshuman13.tilework.BarPart
import io.github.anshuman13.tilework.BarRow
import io.github.anshuman13.tilework.ChartEmpty
import io.github.anshuman13.tilework.ChartLoading
import io.github.anshuman13.tilework.ChartMarker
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
import io.github.anshuman13.tilework.PairBars
import io.github.anshuman13.tilework.PairRow
import io.github.anshuman13.tilework.PartBar
import io.github.anshuman13.tilework.ShareBar
import io.github.anshuman13.tilework.ShareSlice
import io.github.anshuman13.tilework.Sparkline
import io.github.anshuman13.tilework.Swatch
import io.github.anshuman13.tilework.TooltipRow
import io.github.anshuman13.tilework.Treemap
import io.github.anshuman13.tilework.chartColor
import io.github.anshuman13.tilework.color

private fun days(vararg values: Double) =
    values.mapIndexed { i, v -> ChartPoint(DAY.plusDays(i.toLong()).toString(), v) }

private val steps: (Double) -> String = { "%.0f".format(it) }
private val DAYS = days(62.0, 65.0, 61.0, 70.0, 74.0, 71.0, 78.0, 82.0, 80.0, 88.0)
private val OTHER = days(50.0, 52.0, 58.0, 57.0, 60.0, 66.0, 64.0, 69.0, 75.0, 73.0)

val chartsPage = Page(
    "Charts", "LineChart", "BarChart", "PairBars", "CurveChart", "ShareBar", "PartBar", "Sparkline", "Treemap",
    "HeatLegend", "LevelLine", "ChartTooltip", "Axis", "Legend", "Swatch", "ChartEmpty", "ChartLoading"
) {
    LineCharts()
    BarCharts()
    SmallCharts()
    ChartParts()
}

@Composable
private fun LineCharts() {
    Sample("One line, filled", "Line chart, filled") {
        LineChart(listOf(ChartSeries("a", color = chartColor(0), points = DAYS)), steps, "Steps", area = true)
    }
    Sample("Two lines, a baseline and marks", "Two lines with a baseline and marks") {
        LineChart(
            listOf(
                ChartSeries("a", "Noor", chartColor(0), DAYS),
                ChartSeries("b", "Sam", chartColor(1), OTHER)
            ),
            steps,
            "Steps of two people",
            markers = listOf(ChartMarker(DAYS[2].day, "buy"), ChartMarker(DAYS[7].day, "sell")),
            baseline = 60.0
        )
    }
    Sample("Plan and what happened", "Curve chart") {
        CurveChart(
            listOf(
                CurvePoint("Week 1", listOf(10.0, 12.0)),
                CurvePoint("Week 2", listOf(24.0, 22.0)),
                CurvePoint("Week 3", listOf(31.0, 35.0)),
                CurvePoint("Week 4", listOf(null, 50.0))
            ),
            listOf(CurveLine("Done", chartColor(0)), CurveLine("Plan", chartColor(2))),
            steps,
            "Pages read"
        )
    }
}

@Composable
private fun BarCharts() {
    Sample("Gains and losses", "Bar chart with gains and losses") {
        BarChart(
            listOf(BarRow("a", "Food", 120.0), BarRow("b", "Travel", -80.0), BarRow("c", "Home and garden", 45.0)),
            steps,
            "Change by group"
        )
    }
    Sample("Plain, can be tapped", "Plain bar chart, can be tapped") {
        BarChart(
            listOf(BarRow("a", "Monday", 7.0), BarRow("b", "Tuesday", 4.0), BarRow("c", "Wednesday", 9.0)),
            steps,
            "Glasses of water",
            onSelect = {},
            plain = true
        )
    }
    Sample("Two values", "Bars in pairs") {
        PairBars(
            listOf(
                PairRow("a", "January", listOf(40.0, 55.0)),
                PairRow("b", "February", listOf(62.0, 48.0)),
                PairRow("c", "March", listOf(30.0, null))
            ),
            listOf(CurveLine("Last year", chartColor(1)), CurveLine("This year", chartColor(0))),
            steps,
            "Two years"
        )
    }
    Sample("Four parts", "Share bar") {
        ShareBar(
            "Time by task",
            listOf(
                ShareSlice("a", "Digging", 5.0, 0.5),
                ShareSlice("b", "Planting", 2.5, 0.25),
                ShareSlice("c", "Watering", 1.5, 0.15),
                ShareSlice("d", "Rest", 1.0, 0.1)
            ),
            { "$it h" }
        )
    }
    Sample("Without words", "Share bar without words") {
        PartBar(listOf(BarPart(chartColor(0), 0.6f), BarPart(chartColor(1), 0.3f), BarPart(chartColor(2), 0.1f)))
    }
}

@Composable
private fun SmallCharts() {
    Samples("Up, down, neither", side = true) {
        val values = DAYS.map { it.value }
        Part("Sparkline, up") { Sparkline(values, true) }
        Part("Sparkline, down") { Sparkline(values.reversed(), false) }
        Part("Sparkline, neither") { Sparkline(values, null) }
    }
    Sample("Every step", "Treemap with its legend") {
        Treemap(
            listOf("Corn", "Peas", "Beets", "Dill", "Kale", "Leek", "Beans").mapIndexed { i, plant ->
                val step = i - 3
                HeatTile(plant, 10.0 + step, plant, "$step%", step, "$plant, changed $step%")
            },
            "Harvest by plant",
            {}
        )
        HeatLegend()
    }
    Sample("Speech", "Level line for speech") {
        val levels = List(40) { (it * 7 % 10) / 10f }
        LevelLine({ levels }, Modifier.fillMaxWidth())
    }
}

@Composable
private fun ChartParts() {
    Samples("For a chart you draw yourself") {
        Part("Tooltip") {
            ChartTooltip(
                "12 March",
                listOf(
                    TooltipRow("a", "62", "Noor", chartColor(0)),
                    TooltipRow("b", "50", "Sam", chartColor(1))
                ),
                notes = listOf("Rain all day")
            )
        }
        Part("Axis") { Axis("March", "May") }
        Part("Legend") {
            Legend(listOf("Noor", "Sam").mapIndexed { i, n -> ChartSeries(n, n, chartColor(i), DAYS) })
        }
        Part("Swatches") { Side { repeat(7) { Swatch(chartColor(it)) } } }
    }
    Samples("In place of a chart") {
        Part("No data") { ChartEmpty() }
        Part("Loading") { ChartLoading() }
    }
}

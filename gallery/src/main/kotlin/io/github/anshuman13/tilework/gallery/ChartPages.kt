package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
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
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.TooltipRow
import io.github.anshuman13.tilework.Treemap
import io.github.anshuman13.tilework.chartColor
import io.github.anshuman13.tilework.color

private fun days(vararg values: Double) =
    values.mapIndexed { i, v -> ChartPoint(DAY.plusDays(i.toLong()).toString(), v) }

private val steps: (Double) -> String = { "%.0f".format(it) }
private val DAYS = days(62.0, 65.0, 61.0, 70.0, 74.0, 71.0, 78.0, 82.0, 80.0, 88.0)
private val OTHER = days(50.0, 52.0, 58.0, 57.0, 60.0, 66.0, 64.0, 69.0, 75.0, 73.0)

val chartPages = listOf(
    Page("LineChart") {
        Sample("One line, filled") {
            LineChart(listOf(ChartSeries("a", color = chartColor(0), points = DAYS)), steps, "Steps", area = true)
        }
        Sample("Two lines, a baseline and marks") {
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
        Sample("Empty") { LineChart(emptyList(), steps, "Steps") }
    },
    Page("BarChart") {
        Sample("Gains and losses") {
            BarChart(
                listOf(BarRow("a", "Food", 120.0), BarRow("b", "Travel", -80.0), BarRow("c", "Home and garden", 45.0)),
                steps,
                "Change by group"
            )
        }
        Sample("Plain, can be tapped") {
            BarChart(
                listOf(BarRow("a", "Monday", 7.0), BarRow("b", "Tuesday", 4.0), BarRow("c", "Wednesday", 9.0)),
                steps,
                "Glasses of water",
                onSelect = {},
                plain = true
            )
        }
    },
    Page("PairBars") {
        Sample("Two values") {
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
    },
    Page("CurveChart") {
        Sample("Plan and what happened") {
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
    },
    Page("ShareBar", "PartBar") {
        Sample("Without words") {
            PartBar(listOf(BarPart(chartColor(0), 0.6f), BarPart(chartColor(1), 0.3f), BarPart(chartColor(2), 0.1f)))
        }
        Sample("Four parts") {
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
    },
    Page("Sparkline") {
        Sample("Up, down, neither") {
            val values = DAYS.map { it.value }
            Side {
                Sparkline(values, true)
                Sparkline(values.reversed(), false)
                Sparkline(values, null)
            }
        }
    },
    Page("Treemap", "HeatLegend") {
        Sample("Every step") {
            Treemap(
                listOf(-3, -2, -1, 0, 1, 2, 3).map {
                    HeatTile("$it", 10.0 + it, "Item ${it + 4}", "$it%", it, "Item ${it + 4}, changed $it%")
                },
                "Seven items",
                {}
            )
            HeatLegend()
        }
    },
    Page("LevelLine") {
        Sample("Speech") {
            val levels = List(40) { (it * 7 % 10) / 10f }
            LevelLine({ levels }, Modifier.fillMaxWidth())
        }
    },
    Page("ChartTooltip", "Axis", "Legend", "Swatch") {
        Sample("For a chart you draw yourself") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                ChartTooltip(
                    "12 March",
                    listOf(
                        TooltipRow("a", "62", "Noor", chartColor(0)),
                        TooltipRow("b", "50", "Sam", chartColor(1))
                    ),
                    notes = listOf("Rain all day")
                )
                Axis("March", "May")
                Legend(listOf("Noor", "Sam").mapIndexed { i, n -> ChartSeries(n, n, chartColor(i), DAYS) })
                Side { (0..6).forEach { Swatch(chartColor(it)) } }
            }
        }
    },
    Page("ChartEmpty", "ChartLoading") {
        Sample("In place of a chart") {
            ChartEmpty()
            ChartLoading()
        }
    },
)

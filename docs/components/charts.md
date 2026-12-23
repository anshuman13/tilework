---
title: Charts
group: Marks and content
summary: Values as lines, bars and tiles.
names: [LineChart, BarChart, PairBars, CurveChart, ShareBar, PartBar, BarPart, Sparkline, Treemap, LevelLine, ChartSeries, ChartPoint, ChartMarker, BarRow, PairRow, CurvePoint, CurveLine, ShareSlice, HeatTile, chartColor, HeatLegend, Legend, Swatch, Axis, ChartTooltip, TooltipRow, ChartEmpty, ChartLoading]
related: [stat-tile, table, meter]
since: 0.1.0
---

## When to use

| You want to show | Use |
|---|---|
| Values over days | `LineChart` |
| The trend in a row of a list | `Sparkline` |
| Named values beside each other | `BarChart` |
| Two or more values for each name | `PairBars` |
| Values over steps that are not days | `CurveChart` |
| The parts of a whole | `ShareBar` |
| Many values and how they changed | `Treemap` |
| A sound while it is recorded | `LevelLine` |

## When not to use

- For one number, use a [`StatTile`](stat-tile.md).
- For exact values that people look up, use a [`Table`](table.md).
- For a value against a limit, use a [`Meter`](meter.md).

## Example

<!-- code: LineChartSample -->
```kotlin
LineChart(
    series = listOf(ChartSeries("oslo", "Oslo", chartColor(0), WEEK)),
    format = { "$it°" },
    label = "Temperature in the first week of May",
    area = true
)
```
<!-- end -->

## Variants

![A line over days with the space under it filled](images/charts-one-line-filled-light.png)

![Two lines with a dashed baseline and triangles for two events](images/charts-two-lines-a-baseline-and-marks-light.png)

A touch on a `LineChart` shows the values of that day.

![Bars to the right for gains and to the left for losses](images/charts-gains-and-losses-light.png)

![Bars of one colour](images/charts-plain-can-be-tapped-light.png)

Set `plain` on a `BarChart` when the sign means nothing.

<!-- code: BarChartSample -->
```kotlin
BarChart(
    rows = listOf(BarRow("mon", "Monday", 3.0), BarRow("tue", "Tuesday", 5.0)),
    format = { "${it.toInt()}" },
    label = "Notes written on each day",
    plain = true
)
```
<!-- end -->

![Two bars for each name](images/charts-two-values-light.png)

<!-- code: PairBarsSample -->
```kotlin
PairBars(
    rows = listOf(PairRow("food", "Food", listOf(310.0, 280.0)), PairRow("trips", "Trips", listOf(90.0, 160.0))),
    series = listOf(CurveLine("April", chartColor(0)), CurveLine("May", chartColor(1))),
    format = { "${it.toInt()}" },
    label = "Spending in April and May"
)
```
<!-- end -->

![A solid line with dots and a dashed line](images/charts-plan-and-what-happened-light.png)

<!-- code: CurveChartSample -->
```kotlin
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
```
<!-- end -->

![One bar split in four, with names and percentages under it](images/charts-four-parts-light.png)

<!-- code: ShareBarSample -->
```kotlin
ShareBar(
    label = "Storage",
    rows = listOf(ShareSlice("photos", "Photos", 6.0, 0.75), ShareSlice("music", "Music", 2.0, 0.25)),
    format = { "${it.toInt()} GB" }
)
```
<!-- end -->

![A thin bar in three colours](images/charts-without-words-light.png)

A `PartBar` is only the bar, for a page whose rows name the parts. TalkBack skips it.

<!-- code: PartBarSample -->
<!-- end -->

![Three small lines: up, down and grey](images/charts-up-down-neither-light.png)

<!-- code: SparklineSample -->
```kotlin
ListRow("Steps", state = { Sparkline(listOf(6.0, 7.5, 7.0, 8.4), up = true) }, fitState = true)
```
<!-- end -->

![Tiles from a large loss to a large gain, with the legend under them](images/charts-every-step-light.png)

<!-- code: TreemapSample -->
```kotlin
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
```
<!-- end -->

![A line of sound levels](images/charts-speech-light.png)

<!-- code: LevelLineSample -->
```kotlin
val levels = remember { mutableStateListOf(0.1f, 0.4f, 0.8f, 0.5f, 0.2f) }
LevelLine(levels = { levels }, Modifier.fillMaxWidth())
```
<!-- end -->

![A tooltip, an axis and a legend](images/charts-for-a-chart-you-draw-yourself-light.png)

`ChartTooltip`, `Axis`, `Legend` and `Swatch` give a chart of your own the same look.

<!-- code: ChartTooltipSample -->
```kotlin
ChartTooltip("2 May", listOf(TooltipRow("oslo", "9.5°", "Oslo", chartColor(0))))
```
<!-- end -->

## States

![The lines "Nothing to show" and "Loading"](images/charts-in-place-of-a-chart-light.png)

A chart without values says so by itself. `ChartEmpty` and `ChartLoading` are for a chart of your own.

## Do and don't

- Do say in the title what people should see: "Steps this week".
- Do take the colours of the series from `chartColor`, in order.
- Do keep a `LineChart` to about four lines.
- Don't compare parts of a whole when there are more than about six. Put the small ones together.
- Don't use the gain and loss colours for things that are not good or bad.

## Accessibility

- `label` is what TalkBack reads for a chart. Say what it shows, and give the most important value.
- Every series has a name as well as a colour.
- Put the exact numbers in a `Table` when people need them.

## API

### LineChart

Values over days, one line for each series; a touch shows the values of that day.

| Name | Type | Default | What it does |
|---|---|---|---|
| `series` | `List<ChartSeries>` | required | The lines. |
| `format` | `(Double) -> String` | required | Writes a value as text. |
| `label` | `String` | required | What the chart shows. TalkBack reads it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `markers` | `List<ChartMarker>` | `emptyList()` | Triangles on the first line, for days when something happened. |
| `baseline` | `Double?` | `null` | A dashed line at this value. |
| `log` | `Boolean` | `false` | Uses a scale where equal distances are equal percentages. |
| `area` | `Boolean` | `false` | Fills the space under the first line. |

### BarChart

Compares named values, gains to the right and losses to the left; `plain` when the sign means nothing.

| Name | Type | Default | What it does |
|---|---|---|---|
| `rows` | `List<BarRow>` | required | The bars, in the order they show. |
| `format` | `(Double) -> String` | required | Writes a value as text. |
| `label` | `String` | required | What the chart shows. TalkBack reads it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onSelect` | `((String) -> Unit)?` | `null` | Gets the `key` of a tapped bar; null when a tap does nothing. |
| `plain` | `Boolean` | `false` | Gives all bars one colour. |

### PairBars

Compares two or more values in each row; a tap on a row shows the numbers.

| Name | Type | Default | What it does |
|---|---|---|---|
| `rows` | `List<PairRow>` | required | The groups of bars. |
| `series` | `List<CurveLine>` | required | The name and colour of each bar in a group. |
| `format` | `(Double) -> String` | required | Writes a value as text. |
| `label` | `String` | required | What the chart shows. TalkBack reads it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### CurveChart

Values over named steps in place of days; the first line is solid with dots, the others are dashed.

| Name | Type | Default | What it does |
|---|---|---|---|
| `points` | `List<CurvePoint>` | required | The steps, with a value for each line. |
| `lines` | `List<CurveLine>` | required | The name and colour of each line. |
| `format` | `(Double) -> String` | required | Writes a value as text. |
| `label` | `String` | required | What the chart shows. TalkBack reads it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### ShareBar

Shares of a whole as one split bar, with label, value and percent under it; hidden below `min` rows.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | What is split. TalkBack reads it. |
| `rows` | `List<ShareSlice>` | required | The parts, the largest first. |
| `format` | `(Double) -> String` | required | Writes a value as text. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `min` | `Int` | `2` | The fewest parts it shows for. |

### Sparkline

A small line without axes for a list row; `up` picks the gain or loss colour, null is grey.

| Name | Type | Default | What it does |
|---|---|---|---|
| `closes` | `List<Double>` | required | The values, from old to new. |
| `up` | `Boolean?` | required | The gain colour for true, the loss colour for false, grey for null. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Treemap

Tiles sized by value and coloured by change; a tap opens a tile, a long press shows its title below.

| Name | Type | Default | What it does |
|---|---|---|---|
| `tiles` | `List<HeatTile>` | required | The tiles. |
| `label` | `String` | required | What the map shows. TalkBack reads it. |
| `onOpen` | `(String) -> Unit` | required | Gets the `key` of a tapped tile. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### LevelLine

A sound level from 0 to 1 over time, newest on the right. `levels` is read while drawing, so only the line is redrawn.

| Name | Type | Default | What it does |
|---|---|---|---|
| `levels` | `() -> List<Float>` | required | Gives the levels, from 0 to 1, the newest last. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### ChartSeries

One line of a `LineChart`; a `label` puts its name beside the line or in the legend.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this series from the others. |
| `label` | `String` | `""` | The name in the legend; empty for none. |
| `color` | `Color` | required | The colour of the line, usually from `chartColor`. |
| `points` | `List<ChartPoint>` | required | The values, in the order of their days. |
| `key` | `String,` | `none` | Tells this series from the others. |
| `label` | `String = "",` | `none` | The name in the legend; empty for none. |
| `color` | `Color,` | `none` | The colour of the line, usually from `chartColor`. |
| `points` | `List<ChartPoint>` | `none` | The values, in the order of their days. |
| `day` | `String,` | `none` | The day of the mark, an ISO date. |
| `kind` | `String,` | `none` | "buy" points up, any other points down. |
| `label` | `String = ""` | `none` | What the tooltip says about the mark. |
| `key` | `String,` | `none` | What `onSelect` gets when this bar is tapped. |
| `label` | `String,` | `none` | The name beside the bar. |
| `value` | `Double` | `none` | The length of the bar; it can be below zero. |
| `label` | `String,` | `none` | The name of the step under the chart. |
| `values` | `List<Double?>` | `none` | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### ChartPoint

One value on one day; `day` is an ISO date such as 2026-01-31.

| Name | Type | Default | What it does |
|---|---|---|---|
| `day` | `String` | required | An ISO date, such as 2026-01-31. |
| `value` | `Double` | required | The value on that day. |
| `day` | `String,` | `none` | An ISO date, such as 2026-01-31. |
| `value` | `Double` | `none` | The value on that day. |
| `key` | `String,` | `none` | Tells this series from the others. |
| `label` | `String = "",` | `none` | The name in the legend; empty for none. |
| `color` | `Color,` | `none` | The colour of the line, usually from `chartColor`. |
| `points` | `List<ChartPoint>` | `none` | The values, in the order of their days. |
| `day` | `String,` | `none` | The day of the mark, an ISO date. |
| `kind` | `String,` | `none` | "buy" points up, any other points down. |
| `label` | `String = ""` | `none` | What the tooltip says about the mark. |
| `key` | `String,` | `none` | What `onSelect` gets when this bar is tapped. |
| `label` | `String,` | `none` | The name beside the bar. |
| `value` | `Double` | `none` | The length of the bar; it can be below zero. |
| `label` | `String,` | `none` | The name of the step under the chart. |
| `values` | `List<Double?>` | `none` | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### ChartMarker

A triangle on the first line of a `LineChart`: up for the `kind` "buy", down for any other.

| Name | Type | Default | What it does |
|---|---|---|---|
| `day` | `String` | required | The day of the mark, an ISO date. |
| `kind` | `String` | required | "buy" points up, any other points down. |
| `label` | `String` | `""` | What the tooltip says about the mark. |
| `day` | `String,` | `none` | The day of the mark, an ISO date. |
| `kind` | `String,` | `none` | "buy" points up, any other points down. |
| `label` | `String = ""` | `none` | What the tooltip says about the mark. |
| `key` | `String,` | `none` | What `onSelect` gets when this bar is tapped. |
| `label` | `String,` | `none` | The name beside the bar. |
| `value` | `Double` | `none` | The length of the bar; it can be below zero. |
| `label` | `String,` | `none` | The name of the step under the chart. |
| `values` | `List<Double?>` | `none` | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### BarRow

One bar of a `BarChart`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | What `onSelect` gets when this bar is tapped. |
| `label` | `String` | required | The name beside the bar. |
| `value` | `Double` | required | The length of the bar; it can be below zero. |
| `key` | `String,` | `none` | What `onSelect` gets when this bar is tapped. |
| `label` | `String,` | `none` | The name beside the bar. |
| `value` | `Double` | `none` | The length of the bar; it can be below zero. |
| `label` | `String,` | `none` | The name of the step under the chart. |
| `values` | `List<Double?>` | `none` | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### PairRow

One row of `PairBars`, with a value for each series.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this row from the others. |
| `label` | `String` | required | The name of the row. |
| `values` | `List<Double?>` | required | One value for each series, in the order of the series. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### CurvePoint

One step of a `CurveChart`, with a value for each line; null leaves the line out there.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the step under the chart. |
| `values` | `List<Double?>` | required | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name of the step under the chart. |
| `values` | `List<Double?>` | `none` | One value for each line, in the order of the lines. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### CurveLine

The name and colour of one line of a `CurveChart` or one bar of `PairBars`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name in the legend. |
| `color` | `Color` | required | The colour, usually from `chartColor`. |
| `label` | `String,` | `none` | The name in the legend. |
| `color` | `Color` | `none` | The colour, usually from `chartColor`. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `label` | `String,` | `none` | The name of the row. |
| `values` | `List<Double?>` | `none` | One value for each series, in the order of the series. |

### ShareSlice

One part of a `ShareBar`; `share` is 0 to 1.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this part from the others. |
| `label` | `String` | required | The name of the part. |
| `value` | `Double` | required | The value itself, shown as text. |
| `share` | `Double` | required | The part of the whole, from 0 to 1. |
| `key` | `String,` | `none` | Tells this part from the others. |
| `label` | `String,` | `none` | The name of the part. |
| `value` | `Double,` | `none` | The value itself, shown as text. |
| `share` | `Double` | `none` | The part of the whole, from 0 to 1. |

### HeatTile

One tile of a `Treemap`; `step` is -3 to 3, from the largest loss to the largest gain.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | What `onOpen` gets when the tile is tapped. |
| `value` | `Double` | required | How large the tile is, compared with the others. |
| `symbol` | `String` | required | The short name on the tile. |
| `pct` | `String` | required | The change, as text on the tile. |
| `step` | `Int` | required | The colour, from -3 for the largest loss to 3 for the largest gain. |
| `title` | `String` | required | The full name, shown by a long press. |
| `key` | `String,` | `none` | What `onOpen` gets when the tile is tapped. |
| `value` | `Double,` | `none` | How large the tile is, compared with the others. |
| `symbol` | `String,` | `none` | The short name on the tile. |
| `pct` | `String,` | `none` | The change, as text on the tile. |
| `step` | `Int,` | `none` | The colour, from -3 for the largest loss to 3 for the largest gain. |
| `title` | `String` | `none` | The full name, shown by a long press. |

### chartColor

The colour of series number `i`, from 0; after the sixth it is grey.

```kotlin
fun chartColor(i: Int): Color
```

### HeatLegend

What the colours of a `Treemap` mean; place it under the map.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Legend

Names and colours of the series, on one line that scrolls sideways; `LineChart` shows its own.

| Name | Type | Default | What it does |
|---|---|---|---|
| `series` | `List<ChartSeries>` | required | The lines to name. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Swatch

The small colour square that names a series in a legend of your own.

| Name | Type | Default | What it does |
|---|---|---|---|
| `color` | `Color` | required | The colour of the series. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Axis

The first and last label of an axis, for a chart you draw yourself.

| Name | Type | Default | What it does |
|---|---|---|---|
| `start` | `String` | required | The first label. |
| `end` | `String` | required | The last label. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `vertical` | `Boolean` | `false` | Puts the labels under each other, for the axis at the side. |

### ChartTooltip

The values at the touched place, for a chart you draw yourself; `LineChart` shows its own.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The day or place that was touched. |
| `rows` | `List<TooltipRow>` | required | The values there. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `notes` | `List<String>` | `emptyList()` | More lines under the values. |

### TooltipRow

One value in a `ChartTooltip`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this row from the others. |
| `value` | `String` | required | The value as text. |
| `label` | `String` | `""` | The name of the value; empty for none. |
| `color` | `Color?` | `null` | The colour square before the row; null for none. |
| `key` | `String,` | `none` | Tells this row from the others. |
| `value` | `String,` | `none` | The value as text. |
| `label` | `String = "",` | `none` | The name of the value; empty for none. |
| `color` | `Color? = null` | `none` | The colour square before the row; null for none. |

### ChartEmpty

The line in place of a chart that has no values.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `text` | `String` | `LocalStrings.current.nothingToShow` | What the line says. |

### ChartLoading

The line in place of a chart whose values are on the way.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `text` | `String` | `LocalStrings.current.loading` | What the line says. |

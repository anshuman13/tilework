---
title: Charts
group: Content
summary: Values as lines, bars and tiles.
names: [LineChart, BarChart, PairBars, CurveChart, ShareBar, PartBar, BarPart, Sparkline, Treemap, LevelLine, ChartSeries, ChartPoint, ChartMarker, BarRow, PairRow, CurvePoint, CurveLine, ShareSlice, HeatTile, chartColor, HeatLegend, Legend, Swatch, Axis, ChartTooltip, TooltipRow, ChartEmpty, ChartLoading]
related: [stat-tile, table, meter]
since: 0.1.0
---

## When to use

- `LineChart` for values over days.
- `Sparkline` for the trend in a row of a list.
- `BarChart` for named values beside each other.
- `PairBars` for two or more values for each name.
- `CurveChart` for values over steps that are not days.
- `ShareBar` for the parts of a whole.
- `Treemap` for many values and how they changed.
- `LevelLine` for a sound while it is recorded.

## When not to use

- For one number, use a [stat tile](stat-tile.md).
- For exact values that people look up, use a [table](table.md).
- For a value against a limit, use a [meter](meter.md).

## Example

A touch on a `LineChart` shows the values of that day.

![The temperature of a week as a line with the space under it filled](images/charts-example-light.png)

<!-- code: LineChartSample -->
```kotlin
val degrees = listOf(8.0, 9.5, 9.0, 11.0, 12.5, 12.0, 14.0)
val week = degrees.mapIndexed { i, value -> ChartPoint("2026-05-0${i + 1}", value) }
LineChart(
    series = listOf(ChartSeries("oslo", "Oslo", chartColor(0), week)),
    format = { "$it°" },
    label = "Temperature in the first week of May, up from 8° to 14°",
    area = true
)
```
<!-- end -->

## Variants

### Several lines

For things over the same days. A `baseline` draws a dashed line, and `markers` put a triangle on a day.

![Two lines with a dashed baseline and triangles for two events](images/charts-two-lines-a-baseline-and-marks-light.png)

### Bars

For named values. Set `plain` when the sign means nothing, and all bars get one colour.

![Notes written on Monday, Tuesday and Wednesday](images/charts-bars-light.png)

<!-- code: BarChartSample -->
```kotlin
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
```
<!-- end -->

### Gains and losses

Gains go to the right, losses to the left. A `BarChart` does this without `plain`.

![Food and home went up, travel went down](images/charts-gains-and-losses-light.png)

### Pairs

For two values of each name.

![Food and trips in April and May](images/charts-pairs-light.png)

<!-- code: PairBarsSample -->
```kotlin
PairBars(
    rows = listOf(
        PairRow("food", "Food", listOf(310.0, 280.0)),
        PairRow("trips", "Trips", listOf(90.0, 160.0))
    ),
    series = listOf(CurveLine("April", chartColor(0)), CurveLine("May", chartColor(1))),
    format = { "${it.toInt()}" },
    label = "Spending in April and May"
)
```
<!-- end -->

### Curves

For other steps than days. The first line is solid with dots, the others are dashed. A null leaves a point out.

![The pace of today and of the last run](images/charts-curves-light.png)

<!-- code: CurveChartSample -->
```kotlin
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
```
<!-- end -->

### Parts of a whole

For up to six parts, with their names.

![Storage split in photos, music and notes](images/charts-parts-of-a-whole-light.png)

<!-- code: ShareBarSample -->
```kotlin
ShareBar(
    label = "Storage",
    rows = listOf(
        ShareSlice("photos", "Photos", 6.0, 0.6),
        ShareSlice("music", "Music", 3.0, 0.3),
        ShareSlice("notes", "Notes", 1.0, 0.1)
    ),
    format = { "${it.toInt()} GB" }
)
```
<!-- end -->

### Bar alone

When the page names the parts. TalkBack skips a `PartBar`.

![A line of text with a thin bar in three colours under it](images/charts-bar-alone-light.png)

<!-- code: PartBarSample -->
```kotlin
val parts = listOf(0.6f, 0.3f, 0.1f)
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Text("6 of 10 GB are photos")
    PartBar(parts.mapIndexed { i, share -> BarPart(chartColor(i), share) })
}
```
<!-- end -->

### Small lines

For the trend in a list row. `up` sets the colour: true, false, or null for neither.

![Steps with a green line that goes up, and Sleep with a red one that goes down](images/charts-small-lines-light.png)

<!-- code: SparklineSample -->
```kotlin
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
```
<!-- end -->

### Tiles

Size is the value, colour the change. `step` goes from -3 to 3, and a `HeatLegend` explains it.

![Five plants from a gain to a loss, with the legend under them](images/charts-tiles-light.png)

<!-- code: TreemapSample -->
```kotlin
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
```
<!-- end -->

### Sound

For a voice while it is recorded. Add the newest level at the end of `levels`.

![A line of sound levels](images/charts-sound-light.png)

<!-- code: LevelLineSample -->
```kotlin
val levels = remember { List(80) { (it * 7 % 10) / 10f } }
LevelLine(levels = { levels }, Modifier.fillMaxWidth())
```
<!-- end -->

### Your own chart

`ChartTooltip`, `Axis`, `Legend` and `Swatch` give a chart of your own the same look.

![A card with the temperature of two cities on 2 May](images/charts-your-own-chart-light.png)

<!-- code: ChartTooltipSample -->
```kotlin
ChartTooltip(
    "2 May",
    listOf(
        TooltipRow("oslo", "9.5°", "Oslo", chartColor(0)),
        TooltipRow("turku", "7°", "Turku", chartColor(1))
    ),
    notes = listOf("Rain all day")
)
```
<!-- end -->

## States

### Empty and loading

A line, bar or curve chart without values says so by itself. The other charts then show nothing, so put a `ChartEmpty` there. A `ChartLoading` stands in place of any chart while its values load.

![The lines "Nothing to show" and "Loading"](images/charts-in-place-of-a-chart-light.png)

## Do and don't

- Do say in the title what people should see: "Steps this week".
- Do take the colours of the series from `chartColor`, in order.
- Do keep a `LineChart` to about four lines.
- Don't compare parts of a whole when there are more than about six. Put the small ones together.
- Don't use the gain and loss colours for things that are not good or bad.

## Accessibility

- `label` is what TalkBack reads for a chart. Say what it shows, and give the most important value.
- Give every series a `label`, so nobody has to go by its colour.
- A `Sparkline` is not read. Say in the row whether it goes up or down.
- With a large text size an axis shows fewer labels, so they do not touch.
- TalkBack cannot reach the values that a touch shows. Put them in a `Table` when people need them.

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
| `area` | `Boolean` | `false` | Fills the space under the line, when there is only one. |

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

### PartBar

The parts of a whole side by side in one thin bar, without words. TalkBack skips it, so name the parts in the rows under it; `ShareBar` brings its own names.

| Name | Type | Default | What it does |
|---|---|---|---|
| `parts` | `List<BarPart>` | required | The parts, the largest first. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### BarPart

One part of a `PartBar`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `color` | `Color` | required | The colour of the part. |
| `share` | `Float` | required | Its size, compared with the other parts. |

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

### ChartPoint

One value on one day; `day` is an ISO date such as 2026-01-31.

| Name | Type | Default | What it does |
|---|---|---|---|
| `day` | `String` | required | An ISO date, such as 2026-01-31. |
| `value` | `Double` | required | The value on that day. |

### ChartMarker

A triangle on the first line of a `LineChart`: up for the `kind` "buy", down for any other.

| Name | Type | Default | What it does |
|---|---|---|---|
| `day` | `String` | required | The day of the mark, an ISO date. |
| `kind` | `String` | required | "buy" points up, any other points down. |
| `label` | `String` | `""` | What the tooltip says about the mark. |

### BarRow

One bar of a `BarChart`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | What `onSelect` gets when this bar is tapped. |
| `label` | `String` | required | The name beside the bar. |
| `value` | `Double` | required | The length of the bar; it can be below zero. |

### PairRow

One row of `PairBars`, with a value for each series.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this row from the others. |
| `label` | `String` | required | The name of the row. |
| `values` | `List<Double?>` | required | One value for each series, in the order of the series; one below zero has no bar. |

### CurvePoint

One step of a `CurveChart`, with a value for each line; null leaves the line out there.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the step under the chart. |
| `values` | `List<Double?>` | required | One value for each line, in the order of the lines. |

### CurveLine

The name and colour of one line of a `CurveChart` or one bar of `PairBars`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name in the legend. |
| `color` | `Color` | required | The colour, usually from `chartColor`. |

### ShareSlice

One part of a `ShareBar`; `share` is 0 to 1.

| Name | Type | Default | What it does |
|---|---|---|---|
| `key` | `String` | required | Tells this part from the others. |
| `label` | `String` | required | The name of the part. |
| `value` | `Double` | required | The value itself, shown as text. |
| `share` | `Double` | required | The part of the whole, from 0 to 1. |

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

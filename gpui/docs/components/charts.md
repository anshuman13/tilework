---
title: Charts
group: Content
summary: Shows how values change over days, as a line.
names: [chart::chart, chart::Chart, chart::Series, chart::Stroke, chart::Reading, chart::cursor, chart::Cursor, chart::head, chart::head_of, chart::spark, chart::number_text, chart::percent_text, chart::day_text]
also: [graph, plot, line chart, sparkline]
related: [bars, heat-map, table]
since: 0.1.0
---

## Example

![A line under the title Price of a night, past year, that rises over a year](images/charts-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Price {
    days: Vec<(String, f64)>,
    pointed: Entity<chart::Cursor>,
}

impl Price {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            // Pairs such as ("2026-05-17", 1240.).
            days: wave(1240., 1420., 60.),
            pointed: chart::cursor(cx),
        }
    }
}

impl Render for Price {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let line = Series::new("Price", c.chart1, self.days.clone());
        let chart = chart::chart("price", &self.pointed, vec![line], chart::number_text);
        kit::group(kit::section("Price of a night, past year", &c), chart)
    }
}
```
<!-- end -->

</details>

## Variants

### In percent

To compare things of different size, `percent` starts every line at 0%.

![Two lines, Train and Plane, that go apart from 0%](images/charts-percent-light.png)

<details>
<summary>Code</summary>

<!-- code: percent -->
```rust
let lines = vec![
    Series::new("Train", c.chart1, wave(0., 14., 4.)),
    Series::new("Plane", c.chart2, wave(0., -6., 3.)),
];
chart::chart("change", &self.pointed, lines, chart::percent_text)
    .percent()
```
<!-- end -->

</details>

### In a row

Beside a number in a list, `chart::spark` draws a small line without axes.

![Oslo with a small green line and 1,300, and Bergen with a small red one and 1,000](images/charts-spark-light.png)

<details>
<summary>Code</summary>

<!-- code: spark -->
```rust
let rows = [("Oslo", "1,300", &up, true), ("Bergen", "1,000", &down, false)].map(|(name, price, days, up)| {
    kit::row(name, &c)
        .child(kit::lines(name, Some("A night, past year".into()), &c))
        .child(chart::spark(days, Some(up), &c))
        .child(kit::end(price, c.fg_strong))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## States

### With the pointer on it

`chart::head_of` shows the value of the day under the pointer, and the newest one without it.

![A line with a mark on one day, and the value of that day over the chart](images/charts-pointed-light.png)

<details>
<summary>Code</summary>

<!-- code: pointed -->
```rust
let head = chart::head_of(&line, &self.pointed, "past year", chart::number_text, cx);
let chart = chart::chart("price", &self.pointed, vec![line], chart::number_text);
```
<!-- end -->

</details>

## When to use

- For values over time
- `chart::spark`, beside a number in a row

## When not to use

- For a few values, use a [table](table.md).
- For amounts side by side or shares of a whole, use [bars](bars.md).
- For one number, use a [stat](stat.md).

## Do and don't

- Do draw at most four lines.
- Do say the period in words.
- Don't use green and red for what is neither good nor bad.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the chart. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves to the value before or after. |
| <kbd>Shift</kbd> <kbd>←</kbd>, <kbd>Shift</kbd> <kbd>→</kbd> | Moves by at least a week. |
| <kbd>Escape</kbd> | Leaves the values. |

## Accessibility

- Each line has its own dashes.
- A screen reader says the names, first and last values, marks, and the day the arrow keys point at. It skips `chart::spark`.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `chart::chart(id, cursor, series, format)` | The chart of one or more series. `format` writes a value beside a line and in the legend, with the decimals it needs: `number_text`, `percent_text` or your own. |
| `chart::cursor(cx)` | A cursor for the page that shows the chart, which draws again when the day changes. |
| `chart::head(value, change, when, c)` | The number over a chart with its change and the period, which become the pointed day's value, change and date. |
| `chart::head_of(line, cursor, when, format, cx)` | The `head` of a chart of one line, which follows its cursor: `when` names the whole period, such as "past year". None when the line has no values. |
| `chart::spark(closes, up, c)` | The small line of a table row: green or red by the direction, muted when it is unknown. It leaves out what is not a finite number. A screen reader does not find it, so put the number or the change beside it as text. |
| `chart::number_text(value)` | A value with at most two decimals, as `Hooks::number_text` writes it. Pass it to `chart` as the format. |
| `chart::percent_text(value)` | A change such as "+1.5%", for the format of a chart that is `percent` and for the change in `head`. |
| `chart::day_text(day)` | "14 Dec", or "14 Dec 2025", as `Hooks::day_text` writes it: the text beside a hovered day's number. `day` counts from 1970, as in `Cursor::day`; one outside the calendar is written as the first. |

### chart::Chart

A line chart, made with `chart`.

| Name | What it does |
| --- | --- |
| `.percent()` | The values are percentages of change: 0% is drawn, and the area lies between it and the line. |
| `.baseline(value)` | A value that is always in view, with a line. `within` can leave it out. |
| `.within(lo, hi)` | The lowest and highest value it shows, whatever the values are: a share of a limit is read against the whole. A line that goes past an end is cut there, with an arrow, and the number of the day stays the true one. Equal ends get room around them. |
| `.log(on)` | Equal heights are equal percentages. Values at or under 0 keep the even scale. With `within` its ends decide: when both are above 0 the scale is by percentage and a value at or under 0 is past the lower end, else it is even. |
| `.marks(trades)` | Trades on the first series, by YYYY-MM-DD day: true points up for a buy, false down for a sell. One on a day without a value is on the next day that has one. |

### chart::Series

A line of a chart: its name for the legend of two or more, its colour, and its points by day.

| Name | What it does |
| --- | --- |
| `chart::Series::new(name, color, points)` | `points` are YYYY-MM-DD days with their values, in any order. Two that are more than a week apart, and more than one and a half times the usual distance, have a hole in the line between them. |
| `.stroke(stroke)` | How the line is drawn. Without it a line alone is solid, and each of several has a stroke of its own. |
| `.read(day)` | The value and change on the day of `Cursor::day`, or at the end without one. |

### chart::Stroke

How a line of a chart is drawn, so that it is known without its colour.

| Name | What it does |
| --- | --- |
| `chart::Stroke::Solid` | A line without gaps. |
| `chart::Stroke::Dashed` | Long dashes, such as for a budget or a forecast. |
| `chart::Stroke::Dotted` | Dots. |
| `chart::Stroke::DashDotted` | A dash and a dot in turn. |

### chart::Reading

What a series says at the pointed day, or at its end without one, for the number over a chart.

### chart::Cursor

The day a chart points at. One per chart on screen: two at once would clear each other's.

| Name | What it does |
| --- | --- |
| `.day()` | The pointed day as days since 1970, for `Series::read`. |
<!-- end -->

</details>

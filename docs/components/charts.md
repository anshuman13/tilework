---
title: Charts
group: Marks and content
summary: Shows how values change over days, as a line.
names: [chart::chart, chart::Chart, chart::Series, chart::Reading, chart::cursor, chart::Cursor, chart::head, chart::head_of, chart::spark, chart::number_text, chart::percent_text, chart::day_text]
related: [table, progress]
since: 0.1.0
---

## When to use

- For values over time, such as a price over a year.
- `chart::spark` for a small line in a row of a table.

## When not to use

- For a few values, use a table. They can be read exactly.
- For shares of a whole, use progress bars under each other.

## Example

![A price of 1,420 with +14.5% over a line that rises over a year](images/charts-example-light.png)

Make the cursor with `chart::cursor` in your view. It holds the day the user points at, and the number over the chart follows it.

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
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .children(chart::head_of(
                &line,
                &self.pointed,
                "past year",
                chart::number_text,
                cx,
            ))
            .child(chart::chart("price", &self.pointed, vec![line], chart::number_text))
    }
}
```
<!-- end -->

## Variants

With `percent` the lines start at 0% and can be compared. Two or more lines get a legend.

![Two lines, Train and Plane, that go apart from 0%](images/charts-percent-light.png)

<!-- code: percent -->
```rust
let lines = vec![
    Series::new("Train", c.chart1, wave(0., 14., 4.)),
    Series::new("Plane", c.chart2, wave(0., -6., 3.)),
];
chart::chart("change", &self.pointed, lines, chart::percent_text).percent()
```
<!-- end -->

![Three small lines: green, red and grey](images/charts-spark-light.png)

<!-- code: spark -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_24)
    .child(chart::spark(&up, Some(true), &c))
    .child(chart::spark(&down, Some(false), &c))
    .child(chart::spark(&up, None, &c))
```
<!-- end -->

## States

Under the pointer the chart shows the day, and the number over it changes to that day.

![A line with a mark on one day, and the value of that day over the chart](images/charts-pointed-light.png)

A chart without points says "No values for this period". Days that are missing for more than a week leave a gap in the line.

## Do and don't

- Do draw at most four lines. The theme has four colours for them.
- Do say the period in words.
- Don't draw a line through days without values.

## Accessibility

- Tab reaches the chart. The left and right arrows go from day to day, with Shift by about a week, and Escape leaves it.
- The chart has no name and its values are not read out. Put the most important number in the text.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `chart::chart(id, cursor, series, format)` | The chart of one or more series. `format` writes a value beside a line and in the legend, with the decimals it needs: `number_text`, `percent_text` or your own. |
| `chart::Chart` | A line chart, made with `chart`. |
| `.percent()` | The values are percentages of change: 0% is drawn, and the area lies between it and the line. |
| `.baseline(value)` | A value that is always in view, with a line. |
| `.within(lo, hi)` | The lowest and highest value it shows, whatever the values are: a share of a limit is read against the whole. Equal ends get room around them. |
| `.log(on)` | Equal heights are equal percentages. Values at or under 0 keep the even scale. |
| `.marks(trades)` | Trades on the first series, by YYYY-MM-DD day: true points up for a buy, false down for a sell. |
| `chart::Series` | A line of a chart: its name for the legend of two or more, its colour, and its points by day. |
| `chart::Series::new(name, color, points)` | `points` are YYYY-MM-DD days with their values, in any order. |
| `.read(day)` | The value and change on the day of `Cursor::day`, or at the end without one. |
| `chart::Reading` | What a series says at the pointed day, or at its end without one, for the number over a chart. |
| `chart::cursor(cx)` | A cursor for the page that shows the chart, which draws again when the day changes. |
| `chart::Cursor` | The day a chart points at. One per chart on screen: two at once would clear each other's. |
| `.day()` | The pointed day as days since 1970, for `Series::read`. |
| `chart::head(value, change, when, c)` | The number over a chart with its change and the period, which become the pointed day's value, change and date. |
| `chart::head_of(line, cursor, when, format, cx)` | The `head` of a chart of one line, which follows its cursor: `when` names the whole period, such as "past year". None when the line has no values. |
| `chart::spark(closes, up, c)` | The small line of a table row: green or red by the direction, muted when it is unknown. It leaves out what is not a finite number. |
| `chart::number_text(value)` | A value with at most two decimals, as `Hooks::number_text` writes it. Pass it to `chart` as the format. |
| `chart::percent_text(value)` | A change such as "+1.5%", for the format of a chart that is `percent` and for the change in `head`. |
| `chart::day_text(day)` | "14 Dec", or "14 Dec 2025", as `Hooks::day_text` writes it: the text beside a hovered day's number. `day` counts from 1970, as in `Cursor::day`; one outside the calendar is written as the first. |
<!-- end -->

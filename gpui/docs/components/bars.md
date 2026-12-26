---
title: Bars
group: Content
summary: Compares amounts in a list, or shows how a whole is split.
names: [chart::bar, chart::Scale, chart::split_bar, chart::split_legend, chart::swatch, chart::Part]
also: [bar chart, stacked bar, share bar, distribution]
related: [charts, heat-map, progress]
since: 0.3.0
---

## Example

![Three days with a bar and a distance each](images/bars-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let days = [("Monday", 8.), ("Tuesday", 5.), ("Wednesday", 12.)];
let scale = Scale::of(days.map(|(_, km)| km));
let rows = days.map(|(day, km)| {
    kit::still_row(day)
        .child(div().w(px(96.)).child(day))
        .child(chart::bar(km, scale, c.accent, &c))
        .child(kit::end(format!("{km} km"), c.fg_strong))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## Variants

### Above and below zero

A value below 0 goes to the left of a line that all rows share.

![Food and Home with green bars to the right, and Travel with a red one to the left](images/bars-changes-light.png)

<details>
<summary>Code</summary>

<!-- code: changes -->
```rust
let budget = [("Food", 120.), ("Travel", -80.), ("Home", 45.)];
let scale = Scale::of(budget.map(|(_, left)| left));
let rows = budget.map(|(name, left)| {
    let color = if left < 0. { c.loss } else { c.gain };
    kit::still_row(name)
        .child(div().w(px(96.)).child(name))
        .child(chart::bar(left, scale, color, &c))
        .child(kit::end(chart::number_text(left), color))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

### Shares of a whole

`chart::split_bar` puts the parts in one bar, and `chart::split_legend` names them.

![One bar in three colours, with Photos, Music and Notes and their sizes under it](images/bars-split-light.png)

<details>
<summary>Code</summary>

<!-- code: split -->
```rust
let parts = [
    Part::new("Photos", 6., c.chart1),
    Part::new("Music", 3., c.chart2),
    Part::new("Notes", 1., c.chart3),
];
let legend = chart::split_legend(&parts, |gb| format!("{gb} GB"), &c);
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_12)
    .child(chart::split_bar(&parts))
    .child(legend)
```
<!-- end -->

</details>

## When to use

- For up to ten amounts of the same kind
- For how a whole is split in a few parts

## When not to use

- For values over time, use a [chart](charts.md).
- For how far one thing is, use a [progress bar](progress.md).
- For many things of different size, use a [heat map](heat-map.md).

## Do and don't

- Do write the number beside each bar.
- Do put more than six parts together as Other.
- Don't give bars of the same kind different colours.

## Accessibility

A screen reader reads the numbers and the legend, and skips the bars.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `chart::bar(value, scale, color, c)` | The bar of one row in a list: to the right for a value above 0, to the left for one below, with a line at 0 when the list has both. A screen reader does not find it, so put the number beside it. |
| `chart::split_bar(parts)` | How a whole is split: one bar with a piece for each part, as wide as its share. A screen reader does not find it, so put the `split_legend` or the numbers beside it. |
| `chart::split_legend(parts, format, c)` | What the pieces of a `split_bar` are: the colour, name and value of each. `format` writes the value. |
| `chart::swatch(color)` | The dot of a series or part in its colour, for a legend or a row of your own. |

### chart::Scale

The scale that the bars of a list share, from the lowest to the highest of their values and always with 0 in it.

| Name | What it does |
| --- | --- |
| `chart::Scale::of(values)` | The scale of these values. What is not a finite number is left out. |

### chart::Part

One part of a `split_bar`, with its name and value for the `split_legend`.

| Name | What it does |
| --- | --- |
| `chart::Part::new(name, value, color)` | A part of 0 or less is left out. Take a chart colour, such as `c.chart1`, another one for each part. |
<!-- end -->

</details>

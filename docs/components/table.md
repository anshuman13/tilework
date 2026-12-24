---
title: Table
group: Content
summary: Shows many things in columns, to compare and sort.
names: [table::table, table::Table, table::Column, table::Row, table::Sort, table::number, tokens::even_digits]
also: [data table, data grid, columns, sorting]
related: [list-row, long-list, charts, pagination]
since: 0.1.0
---

## Example

The page sorts its own rows, and a click on a heading gives the new order.

![A table with Trip and Price. The highest price is first, and an arrow marks the heading Price](images/table-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
const COLUMNS: &[Column] = &[Column::first("Trip", "name"), Column::new("Price", "price", px(110.))];

struct Trips {
    sort: Sort,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let sort = self.sort;
        let mut trips = [("Oslo", 4200.), ("Bergen", 7950.), ("Trondheim", 3100.)];
        trips.sort_by(|a, b| match sort.by {
            "name" => sort.words(a.0, b.0),
            _ => sort.numbers(Some(a.1), Some(b.1)),
        });
        let pick = cx.listener(|trips, sort, _, cx| {
            trips.sort = *sort;
            cx.notify();
        });
        table::table("trips", COLUMNS, sort, pick, trips.len(), move |i, _, _| {
            let (name, price) = trips[i];
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    table::number(chart::number_text(price), c.fg_strong, None, &c),
                ],
            }
        })
        .label("Trips")
    }
}
```
<!-- end -->

</details>

## When to use

- When people compare or sort rows by their numbers

## When not to use

- A list, for a title and one line
- A description list, for facts about one thing

## Do and don't

- Do give a column one number of decimals.
- Do make a column as wide as its longest value. A longer one widens it when it comes into view.
- Do write "-" for what is not known.
- Don't go past about six columns.

## Accessibility

Name the table with `label` and each row with `aria_label`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `table::table(id, columns, sort, pick, n, draw)` | `n` rows that are in the order of `sort` already; `pick` keeps the new order after a click on a heading. `draw` runs for the rows in view only: both get at the page through `cx.processor`. |
| `table::Table` | A table with headings that sort, made with `table`. Tab reaches those headings, and Enter or Space presses one. It scrolls sideways when its columns do not fit. When a column with the focus goes, the nearest heading gets it. A heading that is cut shows in full in a tooltip, under the pointer and on the focus from the keyboard. |
| `.label(text)` | What a screen reader calls it, such as the title over it. |
| `.menu(of)` | What a right click on a row offers, with a key of its own for each row. |
| `.foot(el)` | A last line in the card, such as "Show all 40". |
| `table::Column` | A column of a table. A key that is empty makes a heading that does not sort. |
| `table::Column::first(label, key)` | The first column, with text at the left, which takes the room that is left and at least 96px. A heading that is too long for its column ends in an ellipsis and shows in full in a tooltip. |
| `table::Column::new(label, key, width)` | A column of this width, with its values at the right and digits of one width. It gets wider for a value that does not fit, so that a number is never cut. |
| `.label(text)` | Another heading, for one that is known only when the app runs, such as a translated one. |
| `.wide_only()` | Left out of a narrow table. |
| `table::Row` | A row: its frame with an id and what a click does, and a cell for every column, also those a narrow table leaves out. |
| `table::Sort` | The order of a table: the page keeps it and sorts its rows by it. |
| `table::Sort::down(by)` | Starts at the largest number, or at Z. |
| `table::Sort::up(by)` | Starts at the smallest number, or at A. |
| `.numbers(a, b)` | Compares two numbers in this order. Unknown numbers come last in both orders. |
| `.words(a, b)` | Compares two texts in this order, as `Hooks::word_order` does: "Day 2" is before "Day 10", and capitals count only between texts that are otherwise the same. |
| `table::number(text, color, under, c)` | A number at the right of its column, with a muted one under it. The column gets wider when one of them does not fit. |
| `tokens::even_digits()` | Digits of one width, for `font_features`: numbers that stand under each other line up, and one that changes keeps its width. |
<!-- end -->

</details>

---
title: Table
group: Marks and content
summary: Compares many things by the same few values.
names: [table::table, table::Table, table::Column, table::Row, table::Sort, table::number]
related: [list-row, long-list, charts, pagination]
since: 0.1.0
---

## When to use

- When people compare or sort rows by their numbers.

## When not to use

- When each row has a title and one line about it, use a list.
- For facts about one thing, use a description list.

## Example

![A table with Trip, Nights and Price. The highest price stands first, and an arrow marks the heading Price](images/table-example-light.png)

The page keeps the `Sort` and sorts its own rows. A click on a heading gives the new order.

<!-- code: example -->
```rust
const COLUMNS: &[Column] = &[
    Column::first("Trip", "name"),
    Column::new("Nights", "nights", px(80.)),
    Column::new("Price", "price", px(110.)),
];

struct Trips {
    sort: Sort,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let sort = self.sort;
        let mut trips = [
            ("Oslo", 3., Some(4200.)),
            ("Bergen", 5., Some(7950.)),
            ("Trondheim", 2., None),
        ];
        trips.sort_by(|a, b| match sort.by {
            "name" => sort.words(a.0, b.0),
            "nights" => sort.numbers(Some(a.1), Some(b.1)),
            _ => sort.numbers(a.2, b.2),
        });
        let pick = cx.listener(|trips, sort, _, cx| {
            trips.sort = *sort;
            cx.notify();
        });
        table::table("trips", COLUMNS, sort, pick, trips.len(), move |i, _, _| {
            let (name, nights, price) = trips[i];
            let price = price.map_or("-".into(), chart::number_text);
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    table::number(chart::number_text(nights), c.fg, None, &c),
                    table::number(price, c.fg_strong, None, &c),
                ],
            }
        })
    }
}
```
<!-- end -->

## Variants

- `wide_only` leaves a column out when the table is under 700 px.
- `menu` gives each row a menu at a right click.
- `foot` puts a line under the rows, such as "Show all 40".
- `table::number` can show a second, muted number under the first.

Only the rows in view are built, so a table can have thousands of them.

## Do and don't

- Do start with the order people want most often.
- Do write all numbers of a column with the same number of decimals.
- Do write "-" for a value that is not known. `Sort` puts those last in both orders.
- Don't go past about six columns. Put the rest on the page of the row.

## Accessibility

- A screen reader reads the headings that sort as buttons, but it does not say which one sorts now.
- Tab skips the headings. Offer the order in a menu too, with `menu::select`.
- Give each row an `aria_label`.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `table::table(id, columns, sort, pick, n, draw)` | `n` rows that are in the order of `sort` already; `pick` keeps the new order after a click on a heading. `draw` runs for the rows in view only: both get at the page through `cx.processor`. |
| `table::Table` | A table with headings that sort, made with `table`. |
| `.menu(of)` | What a right click on a row offers, with a key of its own for each row. |
| `.foot(el)` | A last line in the card, such as "Show all 40". |
| `table::Column` | A column of a table. A key that is empty makes a heading that does not sort. |
| `table::Column::first(label, key)` | The first column, with text at the left, which takes the room that is left. |
| `table::Column::new(label, key, width)` | A column of a fixed width, with its values at the right. |
| `.label(text)` | Another heading, for one that is known only when the app runs, such as a translated one. |
| `.wide_only()` | Left out of a narrow table. |
| `table::Row` | A row: its frame with an id and what a click does, and a cell for every column, also those a narrow table leaves out. |
| `table::Sort` | The order of a table: the page keeps it and sorts its rows by it. |
| `table::Sort::down(by)` | Starts at the largest number, or at Z. |
| `table::Sort::up(by)` | Starts at the smallest number, or at A. |
| `.numbers(a, b)` | Compares two numbers in this order. Unknown numbers come last in both orders. |
| `.words(a, b)` | Compares two texts in this order, without regard to capitals. |
| `table::number(text, color, under, c)` | A number at the right of its column, with a muted one under it. |
<!-- end -->

---
title: Tables
group: Patterns
summary: How to size columns, align values and handle narrow windows.
also: [data table, columns, data grid]
related: [table, tag, stat]
since: 0.2.0
---

## How it works

![Bookings with prices of two decimals and their state as a tag. An unknown price is a dash](images/tables-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
// Each column is as wide as its longest value or its heading.
const COLUMNS: &[Column] = &[
    Column::first("Booking", "name"),
    Column::new("Price", "price", px(80.)),
    Column::new("State", "state", px(80.)),
];
let bookings = [
    ("Harbour House", "4,200.00", "Paid", Tone::Ok),
    ("Old Mill", "11,850.50", "Not paid", Tone::Warn),
    ("Cabin by the lake", "-", "Asked for", Tone::Neutral),
];
table::table(
    "bookings",
    COLUMNS,
    Sort::up("name"),
    |_, _, _| println!("sort"),
    bookings.len(),
    move |i, _, _| {
        let (name, price, state, tone) = bookings[i];
        Row {
            frame: kit::row(i, &c).aria_label(name),
            cells: vec![
                kit::cut(name).into_any_element(),
                table::number(price, c.fg_strong, None, &c),
                Tag::new(i, state).tone(tone).into_any_element(),
            ],
        }
    },
)
.label("Bookings")
```
<!-- end -->

</details>

- **Start with the name of the row.** It takes the room that is left.
- **Put numbers at the right,** all with the same decimals.
- **Write "-" for what is not known.** An empty cell or 0 looks like a value.

## When to use

- To compare rows by the same few values

## When not to use

- A list, for a title and one line about it
- The page of the row, for more than about six columns

## Do and don't

- Do put the unit in the heading, such as "Price, kr".
- Do mark columns that can go with `wide_only`. They leave under 700px, and a table that is still too wide scrolls sideways.
- Do colour only the value that needs attention.
- Don't draw lines between columns.

## Accessibility

- Name the table with `label` and each row with `aria_label`.

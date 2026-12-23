---
title: Tables
group: Patterns
summary: How wide a column is, where its values stand, and what gives way when room is short.
related: [table, tag, stat]
since: 0.2.0
---

## When to use

- When rows are compared by the same few values.

## When not to use

- For a title and one line about it, use a list.
- For more than about six columns, move the rest to the page of the row.

## How it works

![Bookings with their state as a tag, their nights, and prices with two decimals. An unknown price is a dash](images/tables-example-light.png)

<!-- code: example -->
```rust
// Each column is as wide as its longest value or its heading.
const COLUMNS: &[Column] = &[
    Column::first("Booking", "name"),
    Column::new("State", "state", px(110.)),
    Column::new("Nights", "nights", px(80.)),
    Column::new("Price", "price", px(110.)),
];
let bookings = [
    ("Harbour House", "Paid", Tone::Ok, "3", "4,200.00"),
    ("Old Mill", "Not paid", Tone::Warn, "12", "11,850.50"),
    ("Cabin by the lake", "Asked for", Tone::Neutral, "2", "-"),
];
table::table(
    "bookings",
    COLUMNS,
    Sort::up("name"),
    |_, _, _| println!("sort"),
    bookings.len(),
    move |i, _, _| {
        let (name, state, tone, nights, price) = bookings[i];
        Row {
            frame: kit::row(i, &c).aria_label(name),
            cells: vec![
                kit::cut(name).into_any_element(),
                Tag::new(i, state).tone(tone).into_any_element(),
                table::number(nights, c.fg, None, &c),
                table::number(price, c.fg_strong, None, &c),
            ],
        }
    },
)
```
<!-- end -->

### Columns

- The first column names the row and takes the room that is left.
- Every other column is as wide as its longest value or heading.
- The most read columns come first.
- A heading is one or two words, never cut, and holds the unit: "Price, kr".

### Values

| Value | How |
| --- | --- |
| Numbers | at the right with `table::number`, all of a column with the same decimals |
| Text | as short as it can be |
| State | a `Tag` with a word |
| Not known | "-", never an empty cell or 0 |
| Times | "3 May", or "2 h ago" where only the age counts |

### Narrow windows

Mark the columns that can go with `wide_only`. They leave under 700px. Try the table at 400, 700 and 1200px.

### Actions

A click on the row opens it. Everything else is in its `menu`.

### Order

Start with what people look for most. `Sort` puts unknown values last both ways.

## Do and don't

- Do put a total in `foot` when people would add it up.
- Do keep a row to one or two lines.
- Don't draw lines between columns.
- Don't colour whole rows, only the value that needs a look.

## Accessibility

- Give each row an `aria_label`.
- Which column sorts is not read out. Offer it in a menu too: `menu::select` with "By price".

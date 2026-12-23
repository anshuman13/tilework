---
title: Tables
group: Patterns
summary: How wide a column is, where its values stand, and what gives way when room is short.
related: [table, tag, stat]
since: 0.2.0
---

## When to use

- When rows are compared by the same few values. The page Table has the component.

## When not to use

- For a title and one line about it, use a list. It is easier to read in a narrow window.
- For more than about six columns, show the most used ones and put the rest on the page of the row.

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

- The first column names the row. It takes the room that is left, and a long name is cut and shown in full in a tooltip.
- Every other column has a fixed width: that of its longest value or its heading, whichever is wider.
- Order them by how often they are read. What belongs together stands side by side.
- A heading is one or two words, never cut. Put a unit in the heading ("Price, kr") and leave it out of every cell.

### Values

| Value | How |
| --- | --- |
| Numbers | at the right with `table::number`, all of a column with the same decimals |
| Text | as short as it can be. Let the page of the row hold the rest |
| State | a `Tag` with a word, always the same width of column |
| Not known | "-", never an empty cell or 0 |
| Times | "3 May", or "2 h ago" where only the age counts |

### Narrow windows

Mark the columns that can go with `wide_only`. They leave the table under 700px. Never make the names so narrow that they cannot be
told apart. Try the table at 400, 700 and 1200px.

### Actions

A click on the row opens it. Everything else is in its `menu`. A button in every row makes a table hard to read.

### Order

Start with what people look for most often: the newest, the largest or the most late. Rows with an unknown value come last both
ways, which `Sort` does.

## Do and don't

- Do put a total in `foot` when people would add it up themselves.
- Do keep a row to one line, or two with the second number muted.
- Don't draw lines between columns. The space is enough.
- Don't colour whole rows. Colour the one value that needs a look.

## Accessibility

- Give each row an `aria_label` with its name.
- A screen reader does not say which column sorts now. Say it in a menu too: `menu::select` with "By price".

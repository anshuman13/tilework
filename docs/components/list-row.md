---
title: List row
group: Layout
summary: Shows one thing in a list: a title, a muted line and one value at the end.
names: [kit::row, kit::still_row, kit::lines, kit::Title, kit::meta, kit::end, kit::stop, keys::over]
related: [card, long-list, table, menu]
since: 0.1.0
---

## When to use

- For things the user opens, such as trips or messages.
- `kit::still_row` for a row that opens nothing and has at most a button in it.

## When not to use

- To compare numbers, use a table.
- For facts about one thing, use a description list.

## Example

![Oslo and Bergen, each with a tile, a muted line and a date at the right](images/list-row-example-light.png)

`kit::stop` and `keys::over` let the arrow keys move over the rows.

<!-- code: example -->
```rust
let trips = [
    ("Oslo", "Four days, by train", "22 Dec"),
    ("Bergen", "Two days, by plane", "14 Jan"),
];
let rows = trips.map(|(name, about, day)| {
    let row = kit::row(name, &c)
        .aria_label(name)
        .child(kit::tile("calendar", c.hue_blue))
        .child(kit::lines(name, Some(about.into()), &c))
        .child(kit::end(day, c.fg_muted))
        .on_click(move |_, _, _| println!("open {name}"));
    // The arrow keys stop at it.
    kit::stop(row, &c, cx).into_any_element()
});
let list = kit::list(rows.into(), kit::TILE_INSET, &c);
keys::over(div().id("trips"), "Trips", None)
    .child(list)
```
<!-- end -->

## Variants

![A title that is cut with three dots, and a row with an Invite button](images/list-row-long-light.png)

`kit::end` puts times and numbers in a column of one width, so they line up. `kit::meta` takes only the room it needs.

## Do and don't

- Do put what people look for first in the title.
- Do let a click on the whole row open it.
- Do keep to two actions in a row. Put more in its menu.
- Don't repeat the title in the muted line.

## Accessibility

- Give every row an `aria_label`. Without it a screen reader says only that it is a row.
- With `kit::stop`, the arrow keys move from row to row and Enter opens one.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::row(id, c)` | A row of a `list` that opens something: add its `on_click`, and an `aria_label` for screen readers. |
| `kit::still_row(id)` | A row that is not clickable itself, for rows with only a button in them. |
| `kit::lines(title, meta, c)` | A title over a muted line, filling the row. |
| `kit::Title` | What stands first in a row: plain text, which shows in full in a tooltip where it is cut, or an element. |
| `kit::Title::Text` | Plain text. |
| `kit::Title::Drawn` | An element that draws itself. |
| `kit::meta(text, color)` | Trailing muted text in a row, which leaves the title most of the width. |
| `kit::end(text, color)` | The time or number at the end of a row, in a column of one width so that the rows line up. |
| `kit::stop(row, c, cx)` | Makes `row` one the arrows stop at. Also as `kit::stop`. |
| `keys::over(page, context, scroll)` | The page's root: its key context and the arrows. `scroll` is what its rows scroll in; without one they are in a `LongList`. |
<!-- end -->

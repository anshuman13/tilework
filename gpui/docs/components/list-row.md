---
title: List row
group: Layout
summary: Shows one thing in a list: a title, a muted line and one value at the end.
names: [kit::row, kit::still_row, kit::lines, kit::Title, kit::meta, kit::end, kit::stop, kit::stop_on, kit::Stop, kit::at, kit::picked, keys::over, keys::over_own, keys::leave, keys::again, keys::go]
also: [list item, item, cell]
related: [card, long-list, table, menu]
since: 0.1.0
---

## Example

![Oslo and Bergen, each with a muted line and a date at the right](images/list-row-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let trips = [("Oslo", "Four days", "22 Dec"), ("Bergen", "Two days", "14 Jan")];
let rows = trips.map(|(name, about, day)| {
    kit::row(name, &c)
        .aria_label(name)
        .child(kit::lines(name, Some(about.into()), &c))
        .child(kit::end(day, c.fg_muted))
        .on_click(move |_, _, _| println!("open {name}"))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## Variants

`kit::still_row` opens nothing.

![Kim Berg with an Invite button](images/list-row-still-light.png)

<details>
<summary>Code</summary>

<!-- code: still -->
```rust
let row = kit::still_row("kim")
    .child(kit::lines("Kim Berg", None, &c))
    .child(Button::new("invite", "Invite").on_click(|_, _, _| println!("invite")));
```
<!-- end -->

</details>

## States

The row with the keys gets a line at its left.

![Bergen is violet with a line at its left, Oslo is plain](images/list-row-focused-light.png)

<details>
<summary>Code</summary>

<!-- code: focused -->
```rust
let rows = ["Oslo", "Bergen"].map(|name| {
    let row = kit::row(name, &c)
        .aria_label(name)
        .child(kit::lines(name, None, &c))
        .on_click(move |_, _, _| println!("open {name}"));
    kit::stop(row, &c, cx).into_any_element()
});
keys::over(div().id("trips"), "Trips", None)
    .child(kit::list(rows.into(), kit::ROW_PAD, &c))
```
<!-- end -->

</details>

## When to use

- For things the user opens, such as trips or messages

## When not to use

- A table, to compare numbers
- A description list, for facts about one thing

## Do and don't

- Do put what people look for first.
- Do keep to two actions. The rest go in its menu.

## Keyboard

The arrows, Home and End move over the rows with `kit::stop` and `keys::over`. Tab stops once at the list, then at that row's buttons.

## Accessibility

Give a row without `kit::lines` an `aria_label`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::row(id, c)` | A row of a `list` that opens something: add its `on_click`. A screen reader calls it by its `aria_label`, or without one by the plain title of its `lines`. |
| `kit::still_row(id)` | A row that is not clickable itself, for rows with only a button in them. |
| `kit::lines(title, meta, c)` | A title over a muted line, filling the row. In a narrow row the title keeps 96px, or all of a shorter one, and the other parts are cut. Plain text shows in full in a tooltip where it is cut. A `row` without an `aria_label` takes a plain title as its name. |
| `kit::Title` | The first thing in a row: plain text, which shows in full in a tooltip where it is cut, or an element. |
| `kit::Title::Text` | Plain text. |
| `kit::Title::Drawn` | An element that draws itself. |
| `kit::meta(text, color)` | Trailing muted text in a row, which leaves the title most of the width and gives way in a narrow row. It shows in full in a tooltip where it is cut. |
| `kit::end(text, color)` | The time or number at the end of a row, in a column of one width so that the rows line up. |
| `kit::stop(row, c, cx)` | Makes `row` one the arrows stop at. Tab goes from it to the buttons inside it. Also as `kit::stop`. |
| `kit::stop_on(row, on, c, cx)` | `stop` for a list with a chosen row, such as the open item: Tab enters the list at the row that is `on`, until the user leaves it at another. Also as `kit::stop_on`. |
| `kit::Stop` | A row that the arrows stop at, made with `stop` or `stop_on`. You style it and add to it as to the row it was made from. Also as `kit::Stop`. |
| `kit::at(row, focus, c)` | Marks the row that a list's own cursor is on: filled, with a line at its left while the keys are in use. `focus` is what holds the keys of the list; without one the list has them as long as it shows, as a menu does. Also as `kit::at`. |
| `kit::picked(row, keys, c)` | Marks the open row of a list that the arrows move through: as `at` while the list has the `keys`, else only filled. Also as `kit::picked`. |
| `keys::over(page, context, scroll)` | The page's root: its key context, the arrows, Home and End. `scroll` is what its rows scroll in; without one they are in a `LongList`. Tab stops at one row: the one the user left, else the chosen one, else the first. |
| `keys::over_own(page, context, scroll, own)` | `over` for one of two lists that show together: the keys stay in this one, which has the focus `own`. |
| `keys::leave(context, window, cx)` | Remembers the focused row of the page `context`. Call it as the page opens an item, and `again` when the user comes back. |
| `keys::again(context, window, cx)` | Gives the focus back to the row the user left on the page `context`: the one `leave` saw, or the last one the arrows stood on. |
| `keys::go(id, scroll, window, cx)` | Gives the focus to the row `id`, which shows from the next frame on, such as the first one behind "Show all". It is the row in the list with this `scroll`, or when no list on screen has this scroll, the only one with this id. |
<!-- end -->

</details>

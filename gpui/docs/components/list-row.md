---
title: List row
group: Layout
summary: Shows one thing in a list: a title, a muted line and one value at the end.
names: [kit::row, kit::still_row, kit::lines, kit::Title, kit::meta, kit::end, kit::stop, kit::stop_on, kit::Stop, kit::at, kit::picked, keys::over, keys::over_own, keys::leave, keys::again, keys::go, kit::Dragged]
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

### Does not open

When only the button in a row does something, make it with `kit::still_row`. It does not change under the pointer.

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

### Dragged

While a row is dragged, `kit::Dragged` shows its name at the pointer.

![Two rows, and over them a small card with the name Oslo](images/list-row-dragged-light.png)

<details>
<summary>Code</summary>

<!-- code: dragged -->
```rust
let rows = ["Oslo", "Bergen"].map(|name| {
    kit::row(name, &c)
        .child(kit::lines(name, None, &c))
        .on_drag(name, |name, _, _, cx| cx.new(|_| kit::Dragged::new(*name)))
        .into_any_element()
});
let list = kit::list(rows.into(), kit::ROW_PAD, &c);
```
<!-- end -->

</details>

## States

### Under the arrow keys

The row the arrow keys are on is filled and gets a line at its left. `keys::over` moves it.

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

- To compare numbers, use a [table](table.md).
- For facts about one thing, use a [description list](description-list.md).
- For hundreds of rows, use a [long list](long-list.md).

## Do and don't

- Do put what people look for first.
- Do keep to two actions. The rest go in its menu.
- Don't make a right click the only way to an action.

## Keyboard

These work in a list with `keys::over`, whose rows have `kit::stop`.

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the list, and then to the buttons of the row. |
| <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Moves over the rows. |
| <kbd>Enter</kbd> | Opens the row. |

## Accessibility

Give a row without `kit::lines` an `aria_label`.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `kit::row(id, c)` | A row of a `list` that opens something: add its `on_click`. A screen reader calls it by its `aria_label`, or without one by the plain title of its `lines`. |
| `kit::still_row(id)` | A row that is not clickable itself, for rows with only a button in them. |
| `kit::lines(title, meta, c)` | A title over a muted line, filling the row. In a narrow row the title keeps 96px, or all of a shorter one, and the other parts are cut. Plain text shows in full in a tooltip where it is cut. A `row` without an `aria_label` takes a plain title as its name. |
| `kit::meta(text, color)` | Trailing muted text in a row, which leaves the title most of the width and gives way in a narrow row. It shows in full in a tooltip where it is cut. |
| `kit::end(text, color)` | The time or number at the end of a row, in a column of one width so that the rows line up. |
| `kit::stop(row, c, cx)` | Makes `row` one the arrows stop at. Tab goes from it to the buttons inside it. Also as `kit::stop`. |
| `kit::stop_on(row, on, c, cx)` | `stop` for a list with a chosen row, such as the open item: Tab enters the list at the row that is `on`, until the user leaves it at another. Also as `kit::stop_on`. |
| `kit::at(row, focus, c)` | Marks the row that a list's own cursor is on: filled, with a line at its left while the keys are in use. `focus` is what holds the keys of the list; without one the list has them as long as it shows, as a menu does. Also as `kit::at`. |
| `kit::picked(row, keys, c)` | Marks the open row of a list that the arrows move through: as `at` while the list has the `keys`, else only filled. Also as `kit::picked`. |
| `keys::over(page, context, scroll)` | The page's root: its key context, the arrows, Home and End. `scroll` is what its rows scroll in; without one they are in a `LongList`. Tab stops at one row: the one the user left, else the chosen one, else the first. |
| `keys::over_own(page, context, scroll, own)` | `over` for one of two lists that show together: the keys stay in this one, which has the focus `own`. |
| `keys::leave(context, window, cx)` | Remembers the focused row of the page `context`. Call it as the page opens an item, and `again` when the user comes back. |
| `keys::again(context, window, cx)` | Gives the focus back to the row the user left on the page `context`: the one `leave` saw, or the last one the arrows stood on. |
| `keys::go(id, scroll, window, cx)` | Gives the focus to the row `id`, which shows from the next frame on, such as the first one behind "Show all". It is the row in the list with this `scroll`, or when no list on screen has this scroll, the only one with this id. |

### kit::Title

The first thing in a row: plain text, which shows in full in a tooltip where it is cut, or an element.

| Name | What it does |
| --- | --- |
| `kit::Title::Text` | Plain text. |
| `kit::Title::Drawn` | An element that draws itself. |

### kit::Stop

A row that the arrows stop at, made with `stop` or `stop_on`. You style it and add to it as to the row it was made from. Also as `kit::Stop`.

### kit::Dragged

What follows the pointer while a row or card is dragged: its name in a small card. Return it from `on_drag`.

| Name | What it does |
| --- | --- |
| `kit::Dragged::new(name)` | The name of what is dragged. |
<!-- end -->

</details>

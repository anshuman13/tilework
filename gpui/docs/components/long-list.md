---
title: Long list
group: Layout
summary: Draws only the rows in view, for lists of hundreds or more.
names: [in_view::list_in_view, in_view::card_rows, in_view::card_part, in_view::rows_in_view, in_view::blocks_in_view, in_view::list_height, in_view::RowsInView, in_view::LongList, in_view::card_row, in_view::in_column, in_view::Top, in_view::Reveal, in_view::into_view, in_view::follow_focus]
also: [virtual list, virtualized, windowing, scroll area]
related: [list-row, card, table, load-more]
since: 0.1.0
---

## Example

![A list with Day 1 to Day 4 in a frame, with more below](images/long-list-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let days = in_view::list_in_view(10_000, tokens::ROW_H, kit::ROW_PAD, None, &c, move |i, _, _| {
    kit::row(i, &c)
        .h(tokens::ROW_H)
        .child(kit::lines(format!("Day {}", i + 1), None, &c))
        .into_any_element()
});
let page = div().id("days").h(px(180.)).overflow_y_scroll().child(days);
```
<!-- end -->

</details>

## Variants

### Rows of any height

When rows differ in height, use a `LongList`. Its keys hold it in place when rows come or go.

![Rows of one and two lines under each other](images/long-list-unlike-light.png)

<details>
<summary>Code</summary>

<!-- code: unlike -->
```rust
struct Diary {
    list: LongList,
}

impl Render for Diary {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        const N: usize = 10_000;
        // A key for each row, by which the list knows it again.
        self.list
            .set((0..N).map(|i| (format!("day-{i}"), None)).collect(), None);
        let rows = self.list.view(move |i, _, _| {
            let text = if i % 3 == 0 {
                "Snow.\nWe stayed in."
            } else {
                "Out all day."
            };
            let row = kit::still_row(i).child(text).into_any_element();
            let row = in_view::card_row(row, i == 0, i + 1 == N, Some(kit::ROW_PAD), &c);
            in_view::in_column(row, px(0.)).into_any_element()
        });
        framed(div().h(px(180.)).child(rows), &c)
    }
}
```
<!-- end -->

</details>

## When to use

- `in_view::list_in_view`, for rows of one height
- `in_view::LongList`, for rows of any height

## When not to use

- For up to about 100 rows, use the list of a [card](card.md).
- For columns, use a [table](table.md).
- When the rows come from a server, use [load more](load-more.md).

## Do and don't

- Do keep a row cheap to draw. It runs on every scroll.
- Do give a search field too.
- Don't put it in a part that scrolls by itself, unless it is the only one.

## Keyboard

These work in a list with `keys::over`, whose rows have `kit::stop`.

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the list, and then to the buttons of the row. |
| <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Moves over the rows, also to those out of view. |

## Accessibility

Say the total in the header. Only a `LongList` tells a screen reader its number of rows, and not on a Mac.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `in_view::list_in_view(n, row_h, inset, keep, c, draw)` | `kit::list` for many rows of the height `row_h`: the card, and the separators from `inset`. |
| `in_view::card_rows(n, row_h, inset, first, c, draw)` | The rows of `list_in_view` for a card that also has other children; `first` when no child is above them. |
| `in_view::card_part(part, n, row_h, inset, first, c, draw)` | The rows `part` of the `n` in a card that has something between them, such as the text of an open one. |
| `in_view::rows_in_view(n, pitch, draw)` | Many rows of one height that draw their own card or have none: only the ones in view are built. `pitch` is the height of a row. `draw` runs while the page is painted, so it gets its data from the closure or through `cx.processor`. |
| `in_view::blocks_in_view(heights, gap, draw)` | `rows_in_view` for blocks of unlike `heights`, such as the groups of a page, `gap` apart. |
| `in_view::list_height(n, row_h)` | The height of a `list_in_view`: its rows with their separators, and the card's border. |
| `in_view::card_row(row, first, last, inset, c)` | One row of a `kit::list` card, drawn on its own: the sides, the top or bottom edge of the first and last row, and a separator from `inset` over the others. |
| `in_view::in_column(row, above)` | A row in the page's centred column, `above` below the one before it. The outer block takes the list's width, which a flex row does not. |
| `in_view::into_view(scroll, b, window, cx)` | Scrolls so that `b`, a row as laid out in this frame, is in view. |
| `in_view::follow_focus(area, scroll)` | Has a scroll area of your own scroll to a control in it that Tab or an arrow key reaches. A click never scrolls it. It finds the controls of this library and of gpui-kit, but no `div` with a `tab_index` of its own. `kit::page`, `LongList` and `Modal` do this by themselves. |

### in_view::RowsInView

The rows of `rows_in_view` or `card_rows`, to draw as a child.

### in_view::LongList

A long page of rows of any height. Keep one in the state of the page, call `set` on each frame, then draw `view`.

| Name | What it does |
| --- | --- |
| `.ask()` | Scrolls the cursor's row into view at the next `set`. |
| `.ask_part()` | Scrolls to the marked part of a row the next time it is laid out. |
| `.mark(el)` | `el` is a part of a row, for a row that is longer than the view. |
| `.top()` | Back to the start, where a page's add and search fields are. |
| `.at()` | The place it is scrolled to, for `put`. |
| `.put(top)` | Shows the list from there at the next `set`, instead of from the cursor. |
| `.set(rows, cursor)` | The page's rows for this frame. A row with a field brings its focus handle: it is drawn out of view too while it has the focus, so the keys still reach the page. |
| `.view(row)` | The list to draw; `row` draws the row at an index of the last `set`. A screen reader is given the number of rows, and the place of each `kit::row` in view. Name the list with `aria_label`. |

### in_view::Top

Where a page is scrolled to: its offset, or for a long list the row at the top and how far into it.

| Name | What it does |
| --- | --- |
| `in_view::Top::of(scroll)` | The place of a plain scroll. |
| `.put(scroll)` | Moves a plain scroll there. |

### in_view::Reveal

Scrolls a page to its marked row. Keep one in the state of the page.

| Name | What it does |
| --- | --- |
| `.ask()` | Asks for the marked row to be in view at the next frame. |
| `.top()` | Back to the start, where a page's add and search fields are. |
| `.mark(el)` | Marks the row the keys act on. |
<!-- end -->

</details>

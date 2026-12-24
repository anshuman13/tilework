---
title: Load more
group: Navigation
summary: Shows the rest of a list when the user asks for it.
names: [kit::show_all, kit::more_row, kit::more_link, nav::load_more]
also: [show more, infinite scroll]
related: [pagination, long-list, card]
since: 0.1.0
---

## Example

![Three cities in a card, and under them Show all 5 with an arrow](images/load-more-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
#[derive(Default)]
struct Trips {
    all: bool,
    scroll: ScrollHandle,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = if self.all { CITIES.len() } else { 3 };
        let mut rows: Vec<_> = CITIES[..n]
            .iter()
            .map(|city| {
                let row = kit::row(*city, &c)
                    .aria_label(*city)
                    .child(kit::icon("home", px(18.), c.fg_muted))
                    .child(*city)
                    .on_click(move |_, _, _| println!("{city}"));
                kit::stop(row, &c, cx).into_any_element()
            })
            .collect();
        if !self.all {
            let show = cx.listener(move |trips, _, window, cx| {
                trips.all = true;
                keys::go(CITIES[n], &trips.scroll, window, cx);
                cx.notify();
            });
            rows.push(kit::show_all("all", CITIES.len(), &c).on_click(show).into_any_element());
        }
        let page = div().id("trips").overflow_y_scroll().track_scroll(&self.scroll);
        keys::over(
            page.child(kit::list(rows, kit::LEAD_INSET, &c)),
            "Trips",
            Some(&self.scroll),
        )
    }
}
```
<!-- end -->

</details>

## Variants

### On another page

When the rest is on a page of its own, end the card with `kit::more_link`.

![A card with Oslo, and under it a link to 12 more in the archive](images/load-more-link-light.png)

<details>
<summary>Code</summary>

<!-- code: link -->
```rust
let oslo = kit::row("oslo", &c).child("Oslo").into_any_element();
div()
    .flex()
    .flex_col()
    .items_start()
    .gap(tokens::SPACE_8)
    .child(kit::list(vec![oslo], kit::ROW_PAD, &c).w_full())
    .child(kit::more_link("archive", "12 more in the archive", &c))
```
<!-- end -->

</details>

## States

### Ready and loading

When rows come from a server, `nav::load_more` fetches the next ones and says that it loads.

![A Load more button, and one that says Loading with a turning ring](images/load-more-button-light.png)

<details>
<summary>Code</summary>

<!-- code: button -->
```rust
div()
    .child(nav::load_more("more", "Load more", false, |_, _, _| {
        println!("next rows")
    }))
    .child(nav::load_more("busy", "Loading…", true, |_, _, _| {}))
```
<!-- end -->

</details>

## When to use

- `kit::show_all`, for the rest of a short list
- `nav::load_more`, to fetch more rows

## When not to use

- To go to a certain page, use [pagination](pagination.md).
- For many rows in memory, use a [long list](long-list.md).

## Do and don't

- Do say how many there are.
- Don't hide only one row.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the button. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves to it too, when it has `kit::stop`. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Shows the rest. |

## Accessibility

The button goes when it is pressed, so focus the first new row with `keys::go`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::show_all(id, n, c)` | The line under the first rows of a group, `FOLD` of them unless its page says otherwise. Tab reaches it, and Enter or Space presses it. |
| `kit::more_row(id, label, c)` | A muted line at the end of a card that shows more rows. Tab reaches it, and Enter or Space presses it. In `stop` the arrow keys reach it too, after the rows. |
| `kit::more_link(id, label, c)` | A muted line under a card that goes to where the rest of its rows are. Tab reaches it, and Enter or Space opens it. A long text ends in an ellipsis. |
| `nav::load_more(id, label, loading, more)` | The button under a list that gets its next rows, with a ring while it does. |
<!-- end -->

</details>

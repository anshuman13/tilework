---
title: Load more
group: Navigation
summary: Shows the rest of a list when the user asks for it.
names: [kit::show_all, kit::more_row, kit::more_link, nav::load_more]
related: [pagination, long-list, card]
since: 0.1.0
---

## When to use

- `kit::show_all` under the first five to seven rows of a group.
- `kit::more_row` for your own words, such as "Older trips".
- `kit::more_link` when the rest is on another page.
- `nav::load_more` when the rows have to be fetched.

## When not to use

- For one long list, use a long list.
- To jump to a page, use pagination.

## Example

![Three cities in a card, and under them Show all 5 with an arrow](images/load-more-example-light.png)

<!-- code: example -->
```rust
struct Trips {
    all: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = if self.all { CITIES.len() } else { 3 };
        let mut rows: Vec<_> = CITIES[..n]
            .iter()
            .map(|city| {
                kit::row(*city, &c)
                    .child(kit::icon("home", px(18.), c.fg_muted))
                    .child(*city)
                    .into_any_element()
            })
            .collect();
        if !self.all {
            let show = cx.listener(|trips, _, _, cx| {
                trips.all = true;
                cx.notify();
            });
            rows.push(kit::show_all("all", CITIES.len(), &c).on_click(show).into_any_element());
        }
        kit::list(rows, kit::LEAD_INSET, &c)
    }
}
```
<!-- end -->

## Variants

![A card that ends in Older trips, and under it a link to 12 more in the archive](images/load-more-link-light.png)

<!-- code: link -->
```rust
let oslo = kit::row("oslo", &c)
    .child(kit::icon("home", px(18.), c.fg_muted))
    .child("Oslo");
div()
    .flex()
    .flex_col()
    .items_start()
    .gap(tokens::SPACE_8)
    .child(
        kit::list(vec![oslo.into_any_element()], kit::LEAD_INSET, &c)
            .w_full()
            .child(kit::more_row("older", "Older trips", &c)),
    )
    .child(kit::more_link("archive", "12 more in the archive", &c))
```
<!-- end -->

![A Load more button, and one that says Loading with a turning ring](images/load-more-button-light.png)

## Do and don't

- Do say how many there are.
- Do add the new rows under the old ones.
- Don't hide only one row.

## Accessibility

- Tab reaches `load_more`. Wrap the others in `kit::stop` for the arrow keys.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::show_all(id, n, c)` | The line under the first rows of a group, `FOLD` of them unless its page says otherwise. |
| `kit::more_row(id, label, c)` | A muted line at the end of a card that shows more rows. |
| `kit::more_link(id, label, c)` | A muted line under a card that goes to where the rest of its rows are. |
| `nav::load_more(id, label, loading, more)` | The button under a list that gets its next rows, with a ring while it does. |
<!-- end -->

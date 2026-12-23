---
title: Chip
group: Controls
summary: Turns a filter on or off with one click.
names: [kit::chip]
related: [checkbox, tag, segmented-control]
since: 0.1.0
---

## When to use

- To narrow a list down by a few things that can be on at the same time.

## When not to use

- If only one can be on, use a segmented control.
- To show a property that cannot be clicked, use a tag.
- For more than about five filters, use the filter menu beside the search field.

## Example

![Direct is filled, With a bed and Refundable have a border](images/chip-example-light.png)

<!-- code: example -->
```rust
struct Search {
    on: [bool; 3],
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let chips = ["Direct", "With a bed", "Refundable"].into_iter().enumerate();
        let chips = chips.map(|(i, name)| {
            kit::chip(i, name, self.on[i], &c).on_click(cx.listener(move |search, _, _, cx| {
                search.on[i] = !search.on[i];
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(tokens::SPACE_8).children(chips)
    }
}
```
<!-- end -->

## Do and don't

- Do let the list change at once.
- Do place the chips right over the list they filter.
- Don't use a chip to start an action.

## Accessibility

- A screen reader says the text, and whether it is on.
- Tab does not reach it. Add `tab_index(0)` when there is no other way to the filter.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::chip(id, text, on, c)` | A filter chip: muted outline, filled when chosen. |
<!-- end -->
